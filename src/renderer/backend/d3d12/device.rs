use std::cell::RefCell;
use std::rc::Rc;

use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12_FENCE_FLAG_NONE,
    D3D12CreateDevice, D3D12GetDebugInterface, ID3D12CommandAllocator, ID3D12CommandQueue,
    ID3D12Device, ID3D12Fence, ID3D12GraphicsCommandList,
};
use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice2, IDCompositionDevice};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_CREATE_FACTORY_FLAGS,
    DXGI_ERROR_NOT_FOUND, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE, IDXGIAdapter1, IDXGIFactory4,
    IDXGIFactory6,
};
use windows::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows::core::Interface;

use crate::renderer::config::RendererOptions;
use crate::renderer::core::DrawCommand;
use crate::renderer::error::{RenderError, RenderResult};

use super::memory::MemoryAllocator;
use super::target::D3D12TargetInner;

#[derive(Clone)]
pub(crate) struct D3D12Device {
    pub(crate) inner: Rc<D3D12DeviceInner>,
}

pub(crate) struct D3D12DeviceInner {
    pub(crate) device: ID3D12Device,
    pub(crate) queue: ID3D12CommandQueue,
    pub(crate) factory: IDXGIFactory4,
    pub(crate) fence: ID3D12Fence,
    pub(crate) composition: IDCompositionDevice,
    pub(crate) _memory: MemoryAllocator,
    next_fence: std::sync::atomic::AtomicU64,
}

impl D3D12Device {
    pub(crate) fn new(options: RendererOptions) -> RenderResult<Self> {
        if options.enable_debug_layer {
            enable_debug_layer();
        }
        let factory =
            unsafe { CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)) }.map_err(|source| {
                RenderError::Windows {
                    operation: "CreateDXGIFactory2",
                    source,
                }
            })?;
        let (device, adapter_name) = select_device(&factory, options.adapter_preference)?;
        let queue_desc = D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
            ..Default::default()
        };
        let queue = unsafe { device.CreateCommandQueue(&queue_desc) }.map_err(|source| {
            RenderError::Windows {
                operation: "ID3D12Device::CreateCommandQueue",
                source,
            }
        })?;
        let fence = unsafe { device.CreateFence(0, D3D12_FENCE_FLAG_NONE) }.map_err(|source| {
            RenderError::Windows {
                operation: "ID3D12Device::CreateFence",
                source,
            }
        })?;
        let composition =
            unsafe { DCompositionCreateDevice2(None) }.map_err(|source| RenderError::Windows {
                operation: "DCompositionCreateDevice2",
                source,
            })?;
        let memory = MemoryAllocator::new(&device)?;
        log::info!("Takujou D3D12 renderer selected adapter: {adapter_name}");
        Ok(Self {
            inner: Rc::new(D3D12DeviceInner {
                device,
                queue,
                factory,
                fence,
                composition,
                _memory: memory,
                next_fence: std::sync::atomic::AtomicU64::new(0),
            }),
        })
    }

    pub(crate) fn create_frame_context(
        &self,
    ) -> RenderResult<(ID3D12CommandAllocator, ID3D12GraphicsCommandList)> {
        let allocator = unsafe {
            self.inner
                .device
                .CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)
        }
        .map_err(|source| RenderError::Windows {
            operation: "ID3D12Device::CreateCommandAllocator",
            source,
        })?;
        let list: ID3D12GraphicsCommandList = unsafe {
            self.inner
                .device
                .CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)
        }
        .map_err(|source| RenderError::Windows {
            operation: "ID3D12Device::CreateCommandList",
            source,
        })?;
        unsafe { list.Close() }.map_err(|source| RenderError::Windows {
            operation: "ID3D12GraphicsCommandList::Close",
            source,
        })?;
        Ok((allocator, list))
    }

    pub(crate) fn next_fence(&self) -> RenderResult<u64> {
        self.inner
            .next_fence
            .fetch_update(
                std::sync::atomic::Ordering::Relaxed,
                std::sync::atomic::Ordering::Relaxed,
                |value| value.checked_add(1),
            )
            .map(|value| value + 1)
            .map_err(|_| RenderError::InvalidState("submission fence exhausted"))
    }

    pub(crate) fn signal(&self, value: u64) -> RenderResult<()> {
        unsafe { self.inner.queue.Signal(&self.inner.fence, value) }.map_err(|source| {
            RenderError::Windows {
                operation: "ID3D12CommandQueue::Signal",
                source,
            }
        })
    }

    pub(crate) fn completed_fence(&self) -> u64 {
        unsafe { self.inner.fence.GetCompletedValue() }
    }

    pub(crate) fn wait_for_fence(&self, value: u64) -> RenderResult<()> {
        if self.completed_fence() >= value {
            return Ok(());
        }
        let event = unsafe { CreateEventW(None, false, false, None) }.map_err(|source| {
            RenderError::Windows {
                operation: "CreateEventW",
                source,
            }
        })?;
        unsafe { self.inner.fence.SetEventOnCompletion(value, event) }.map_err(|source| {
            let _ = unsafe { CloseHandle(event) };
            RenderError::Windows {
                operation: "ID3D12Fence::SetEventOnCompletion",
                source,
            }
        })?;
        let result = unsafe { WaitForSingleObject(event, INFINITE) };
        let close_result = unsafe { CloseHandle(event) };
        close_result.map_err(|source| RenderError::Windows {
            operation: "CloseHandle",
            source,
        })?;
        if result != WAIT_OBJECT_0 {
            return Err(RenderError::InvalidState("fence wait did not signal"));
        }
        Ok(())
    }

    pub(crate) fn execute(
        &self,
        list: &ID3D12GraphicsCommandList,
        target: &mut D3D12TargetInner,
        commands: &[DrawCommand],
    ) -> RenderResult<()> {
        target.record(list, commands)
    }

    pub(crate) fn check_health(&self) -> RenderResult<()> {
        unsafe { self.inner.device.GetDeviceRemovedReason() }
            .map_err(|source| RenderError::DeviceRemoved(source.to_string()))
    }
}

fn select_device(
    factory: &IDXGIFactory4,
    preference: crate::renderer::config::AdapterPreference,
) -> RenderResult<(ID3D12Device, String)> {
    let mut errors = Vec::new();
    let factory6 = factory.cast::<IDXGIFactory6>().ok();
    for index in 0.. {
        let adapter_result = match preference {
            crate::renderer::config::AdapterPreference::HighPerformance => factory6
                .as_ref()
                .map(|factory| unsafe {
                    factory.EnumAdapterByGpuPreference(index, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE)
                })
                .unwrap_or_else(|| unsafe { factory.EnumAdapters1(index) }),
            crate::renderer::config::AdapterPreference::FirstHardware => unsafe {
                factory.EnumAdapters1(index)
            },
        };
        let adapter = match adapter_result {
            Ok(adapter) => adapter,
            Err(error) if error.code() == DXGI_ERROR_NOT_FOUND => break,
            Err(source) => {
                return Err(RenderError::Windows {
                    operation: "IDXGIFactory4::EnumAdapters1",
                    source,
                });
            }
        };
        let desc = unsafe { adapter.GetDesc1() }.map_err(|source| RenderError::Windows {
            operation: "IDXGIAdapter1::GetDesc1",
            source,
        })?;
        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
            continue;
        }
        let name = String::from_utf16_lossy(
            &desc.Description[..desc
                .Description
                .iter()
                .position(|value| *value == 0)
                .unwrap_or(128)],
        );
        match create_device(&adapter) {
            Ok(device) => return Ok((device, name)),
            Err(error) => errors.push(format!("{name}: {error}")),
        }
        if preference == crate::renderer::config::AdapterPreference::FirstHardware {
            break;
        }
    }
    Err(RenderError::DeviceRemoved(format!(
        "no usable hardware adapter: {}",
        errors.join("; ")
    )))
}

fn create_device(adapter: &IDXGIAdapter1) -> RenderResult<ID3D12Device> {
    let mut device = None;
    unsafe { D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_11_0, &mut device) }.map_err(
        |source| RenderError::Windows {
            operation: "D3D12CreateDevice",
            source,
        },
    )?;
    device.ok_or(RenderError::InvalidState(
        "D3D12CreateDevice returned no device",
    ))
}

fn enable_debug_layer() {
    let mut debug: Option<windows::Win32::Graphics::Direct3D12::ID3D12Debug> = None;
    if unsafe { D3D12GetDebugInterface(&mut debug) }.is_ok()
        && let Some(debug) = debug
    {
        unsafe { debug.EnableDebugLayer() };
    }
}

pub(crate) struct D3D12Frame {
    pub(crate) target: Rc<RefCell<D3D12TargetInner>>,
    pub(crate) device: D3D12Device,
    pub(crate) frame_index: usize,
    pub(crate) submitted: bool,
}

impl D3D12Frame {
    pub(crate) fn submit(mut self, commands: &[DrawCommand]) -> RenderResult<()> {
        let mut target = self.target.borrow_mut();
        target.submit(&self.device, self.frame_index, commands)?;
        self.submitted = true;
        Ok(())
    }
}

impl Drop for D3D12Frame {
    fn drop(&mut self) {
        if !self.submitted
            && let Ok(mut target) = self.target.try_borrow_mut()
        {
            target.abort_frame(self.frame_index);
        }
    }
}
