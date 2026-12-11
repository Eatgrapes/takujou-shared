use std::any::Any;
use std::cell::RefCell;
use std::ffi::c_void;
use std::mem::ManuallyDrop;
use std::rc::Rc;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Direct3D12::{
    D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_DESCRIPTOR_HEAP_DESC, D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
    D3D12_DESCRIPTOR_HEAP_TYPE_RTV, D3D12_RESOURCE_BARRIER, D3D12_RESOURCE_BARRIER_0,
    D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
    D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET,
    D3D12_RESOURCE_TRANSITION_BARRIER, ID3D12CommandAllocator, ID3D12CommandList,
    ID3D12GraphicsCommandList, ID3D12Resource,
};
use windows::Win32::Graphics::DirectComposition::{
    IDCompositionDevice, IDCompositionTarget, IDCompositionVisual,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_IGNORE, DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_R8G8B8A8_UNORM,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_PRESENT, DXGI_PRESENT_ALLOW_TEARING, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1,
    DXGI_SWAP_EFFECT_FLIP_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGISwapChain3,
};
use windows::core::{IUnknown, Interface};

use crate::renderer::config::{PresentMode, TargetOptions};
use crate::renderer::core::{BlendMode, DrawCommand};
use crate::renderer::error::{RenderError, RenderResult};
use crate::renderer::surface::{NativeSurface, SURFACE_TAG_DCOMP_VISUAL, SURFACE_TAG_WIN32_HWND};

use super::device::{D3D12Device, D3D12Frame};

const BUFFER_COUNT: u32 = 2;

pub(crate) struct D3D12Target {
    pub(crate) inner: Rc<RefCell<D3D12TargetInner>>,
}

pub(crate) struct D3D12TargetInner {
    device: D3D12Device,
    swap_chain: IDXGISwapChain3,
    _attachment: Attachment,
    buffers: Vec<BackBuffer>,
    frame_contexts: Vec<FrameContext>,
    rtv_heap: windows::Win32::Graphics::Direct3D12::ID3D12DescriptorHeap,
    rtv_increment: u32,
    size: (u32, u32),
    present_mode: PresentMode,
    recording: Option<usize>,
}

struct BackBuffer {
    resource: ID3D12Resource,
    rtv: D3D12_CPU_DESCRIPTOR_HANDLE,
}

struct FrameContext {
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    submitted: u64,
}

impl D3D12Target {
    pub(crate) fn new(
        device: D3D12Device,
        surface: NativeSurface,
        options: TargetOptions,
    ) -> RenderResult<Self> {
        validate_size(options.size.0, options.size.1)?;
        let swap_chain = create_swap_chain(
            &device,
            &surface,
            options.size,
            options.present_mode,
            options.premultiplied_alpha,
        )?;
        let mut attachment = Attachment::new(&device, surface)?;
        attachment.attach(&swap_chain)?;
        let rtv_heap = unsafe {
            device
                .inner
                .device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                    NumDescriptors: BUFFER_COUNT,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_NONE,
                    NodeMask: 0,
                })
        }
        .map_err(|source| RenderError::Windows {
            operation: "ID3D12Device::CreateDescriptorHeap",
            source,
        })?;
        let rtv_increment = unsafe {
            device
                .inner
                .device
                .GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_RTV)
        };
        let buffers = create_back_buffers(&device, &swap_chain, &rtv_heap, rtv_increment)?;
        let frame_contexts = (0..BUFFER_COUNT)
            .map(|_| {
                let (allocator, list) = device.create_frame_context()?;
                Ok(FrameContext {
                    allocator,
                    list,
                    submitted: 0,
                })
            })
            .collect::<RenderResult<Vec<_>>>()?;
        Ok(Self {
            inner: Rc::new(RefCell::new(D3D12TargetInner {
                device,
                swap_chain,
                _attachment: attachment,
                buffers,
                frame_contexts,
                rtv_heap,
                rtv_increment,
                size: options.size,
                present_mode: options.present_mode,
                recording: None,
            })),
        })
    }

    pub(crate) fn begin_frame(&self) -> RenderResult<D3D12Frame> {
        let mut target = self.inner.borrow_mut();
        target.device.check_health()?;
        if target.recording.is_some() {
            return Err(RenderError::InvalidState("a frame is already recording"));
        }
        let index = unsafe { target.swap_chain.GetCurrentBackBufferIndex() } as usize;
        let submitted = target
            .frame_contexts
            .get(index)
            .ok_or(RenderError::InvalidState("invalid back-buffer index"))?
            .submitted;
        if submitted != 0 {
            target.device.wait_for_fence(submitted)?;
        }
        let resource = target
            .buffers
            .get(index)
            .ok_or(RenderError::InvalidState("invalid back-buffer index"))?
            .resource
            .clone();
        let context = target
            .frame_contexts
            .get_mut(index)
            .ok_or(RenderError::InvalidState("invalid frame context"))?;
        unsafe { context.allocator.Reset() }.map_err(|source| RenderError::Windows {
            operation: "ID3D12CommandAllocator::Reset",
            source,
        })?;
        unsafe { context.list.Reset(&context.allocator, None) }.map_err(|source| {
            RenderError::Windows {
                operation: "ID3D12GraphicsCommandList::Reset",
                source,
            }
        })?;
        transition(
            &context.list,
            &resource,
            D3D12_RESOURCE_STATE_PRESENT,
            D3D12_RESOURCE_STATE_RENDER_TARGET,
        );
        target.recording = Some(index);
        Ok(D3D12Frame {
            target: Rc::clone(&self.inner),
            device: target.device.clone(),
            frame_index: index,
            submitted: false,
        })
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) -> RenderResult<()> {
        let target = Rc::get_mut(&mut self.inner).ok_or(RenderError::InvalidState(
            "cannot resize while a frame is alive",
        ))?;
        let target = target.get_mut();
        target.resize(width, height)
    }
}

impl D3D12TargetInner {
    pub(super) fn record(
        &mut self,
        list: &ID3D12GraphicsCommandList,
        commands: &[DrawCommand],
    ) -> RenderResult<()> {
        let index = self
            .recording
            .ok_or(RenderError::InvalidState("no frame is recording"))?;
        let rtv = self
            .buffers
            .get(index)
            .ok_or(RenderError::InvalidState("invalid back-buffer index"))?
            .rtv;
        let mut clear = None;
        let mut rectangles = Vec::new();
        for command in commands {
            match command {
                DrawCommand::Clear(next) => clear = Some(*next),
                DrawCommand::Rect { rect, paint } => {
                    if paint.blend_mode != BlendMode::Source
                        && !(paint.blend_mode == BlendMode::SourceOver && paint.color.alpha >= 1.0)
                    {
                        return Err(RenderError::UnsupportedFeature(
                            "translucent rectangle blending requires the SkSL GPU pipeline",
                        ));
                    }
                    let Some(rectangle) = clear_rect(*rect, self.size) else {
                        continue;
                    };
                    rectangles.push((rectangle, paint.color));
                }
                DrawCommand::Line { .. } => {
                    return Err(RenderError::UnsupportedFeature(
                        "line pipelines are not initialized in this renderer build",
                    ));
                }
            }
        }
        if let Some(color) = clear {
            let rgba = [color.red, color.green, color.blue, color.alpha];
            unsafe { list.ClearRenderTargetView(rtv, &rgba, None) };
        }
        for (rectangle, color) in rectangles {
            let rgba = [color.red, color.green, color.blue, color.alpha];
            unsafe {
                list.ClearRenderTargetView(rtv, &rgba, Some(std::slice::from_ref(&rectangle)))
            };
        }
        Ok(())
    }

    pub(super) fn submit(
        &mut self,
        device: &D3D12Device,
        frame_index: usize,
        commands: &[DrawCommand],
    ) -> RenderResult<()> {
        if self.recording != Some(frame_index) {
            return Err(RenderError::InvalidState(
                "frame is not the active recording",
            ));
        }
        let list = self
            .frame_contexts
            .get(frame_index)
            .ok_or(RenderError::InvalidState("invalid frame context"))?
            .list
            .clone();
        let resource = self
            .buffers
            .get(frame_index)
            .ok_or(RenderError::InvalidState("invalid back-buffer"))?
            .resource
            .clone();
        device.execute(&list, self, commands)?;
        transition(
            &list,
            &resource,
            D3D12_RESOURCE_STATE_RENDER_TARGET,
            D3D12_RESOURCE_STATE_PRESENT,
        );
        unsafe { list.Close() }.map_err(|source| RenderError::Windows {
            operation: "ID3D12GraphicsCommandList::Close",
            source,
        })?;
        let list: ID3D12CommandList = list.cast().map_err(|source| RenderError::Windows {
            operation: "ID3D12GraphicsCommandList::cast",
            source,
        })?;
        unsafe { device.inner.queue.ExecuteCommandLists(&[Some(list)]) };
        let fence = device.next_fence()?;
        device.signal(fence)?;
        device.check_health()?;
        self.frame_contexts[frame_index].submitted = fence;
        let sync_interval = match self.present_mode {
            PresentMode::Vsync => 1,
            PresentMode::Immediate => 0,
        };
        let present_flags = match self.present_mode {
            PresentMode::Vsync => DXGI_PRESENT(0),
            PresentMode::Immediate => DXGI_PRESENT_ALLOW_TEARING,
        };
        unsafe { self.swap_chain.Present(sync_interval, present_flags).ok() }.map_err(
            |source| RenderError::Windows {
                operation: "IDXGISwapChain3::Present",
                source,
            },
        )?;
        self.recording = None;
        Ok(())
    }

    pub(super) fn abort_frame(&mut self, frame_index: usize) {
        if self.recording == Some(frame_index) {
            if let Some(context) = self.frame_contexts.get(frame_index) {
                let _ = unsafe { context.list.Close() };
            }
            self.recording = None;
        }
    }

    fn resize(&mut self, width: u32, height: u32) -> RenderResult<()> {
        validate_size(width, height)?;
        if self.recording.is_some() {
            return Err(RenderError::InvalidState("cannot resize during a frame"));
        }
        for context in &self.frame_contexts {
            if context.submitted != 0 {
                self.device.wait_for_fence(context.submitted)?;
            }
        }
        self.buffers.clear();
        unsafe {
            self.swap_chain.ResizeBuffers(
                BUFFER_COUNT,
                width,
                height,
                DXGI_FORMAT_R8G8B8A8_UNORM,
                Default::default(),
            )
        }
        .map_err(|source| RenderError::Windows {
            operation: "IDXGISwapChain3::ResizeBuffers",
            source,
        })?;
        self.buffers = create_back_buffers(
            &self.device,
            &self.swap_chain,
            &self.rtv_heap,
            self.rtv_increment,
        )?;
        self.size = (width, height);
        Ok(())
    }
}

fn create_swap_chain(
    device: &D3D12Device,
    surface: &NativeSurface,
    size: (u32, u32),
    present_mode: PresentMode,
    premultiplied_alpha: bool,
) -> RenderResult<IDXGISwapChain3> {
    let mut flags: u32 = 0;
    if present_mode == PresentMode::Immediate {
        flags |= windows::Win32::Graphics::Dxgi::DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING.0 as u32;
    }
    let desc = DXGI_SWAP_CHAIN_DESC1 {
        Width: size.0,
        Height: size.1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        Stereo: false.into(),
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: BUFFER_COUNT,
        Scaling: DXGI_SCALING_STRETCH,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
        AlphaMode: if premultiplied_alpha {
            DXGI_ALPHA_MODE_PREMULTIPLIED
        } else {
            DXGI_ALPHA_MODE_IGNORE
        },
        Flags: flags,
    };
    let chain = if surface.tag() == SURFACE_TAG_WIN32_HWND {
        unsafe {
            device.inner.factory.CreateSwapChainForHwnd(
                &device.inner.queue,
                HWND(surface.handle() as *mut _),
                &desc,
                None,
                None,
            )
        }
    } else if surface.tag() == SURFACE_TAG_DCOMP_VISUAL {
        unsafe {
            device
                .inner
                .factory
                .CreateSwapChainForComposition(&device.inner.queue, &desc, None)
        }
    } else {
        return Err(RenderError::InvalidState("unsupported native surface tag"));
    }
    .map_err(|source| RenderError::Windows {
        operation: "IDXGIFactory4::CreateSwapChainForHwnd",
        source,
    })?;
    chain.cast().map_err(|source| RenderError::Windows {
        operation: "IDXGISwapChain1::cast",
        source,
    })
}

struct Attachment {
    visual: IDCompositionVisual,
    root: Option<IDCompositionTarget>,
    composition: IDCompositionDevice,
    attached: bool,
    _keepalive: Option<std::sync::Arc<dyn Any + Send + Sync>>,
}

impl Attachment {
    fn new(device: &D3D12Device, surface: NativeSurface) -> RenderResult<Self> {
        let (visual, root, composition) = if surface.tag() == SURFACE_TAG_DCOMP_VISUAL {
            let visual = unsafe {
                IDCompositionVisual::from_raw_borrowed(&(surface.handle() as *mut c_void)).cloned()
            }
            .ok_or(RenderError::InvalidState("composition visual is missing"))?;
            let composition = unsafe {
                IDCompositionDevice::from_raw_borrowed(&(surface.device() as *mut c_void)).cloned()
            }
            .ok_or(RenderError::InvalidState("composition device is missing"))?;
            (visual, None, composition)
        } else if surface.tag() == SURFACE_TAG_WIN32_HWND {
            let root = unsafe {
                device
                    .inner
                    .composition
                    .CreateTargetForHwnd(HWND(surface.handle() as *mut _), true)
            }
            .map_err(|source| RenderError::Windows {
                operation: "IDCompositionDevice::CreateTargetForHwnd",
                source,
            })?;
            let visual = unsafe { device.inner.composition.CreateVisual() }.map_err(|source| {
                RenderError::Windows {
                    operation: "IDCompositionDevice::CreateVisual",
                    source,
                }
            })?;
            (visual, Some(root), device.inner.composition.clone())
        } else {
            return Err(RenderError::InvalidState("unsupported native surface tag"));
        };
        Ok(Self {
            visual,
            root,
            composition,
            attached: false,
            _keepalive: surface.into_keepalive(),
        })
    }

    fn attach(&mut self, swap_chain: &IDXGISwapChain3) -> RenderResult<()> {
        self.attached = true;
        let result = (|| unsafe {
            self.visual.SetContent(swap_chain)?;
            if let Some(root) = &self.root {
                root.SetRoot(&self.visual)?;
            }
            self.composition.Commit()
        })();
        result.map_err(|source| RenderError::Windows {
            operation: "DirectComposition attachment",
            source,
        })
    }

    fn detach(&mut self) {
        if !std::mem::take(&mut self.attached) {
            return;
        }
        let result = (|| unsafe {
            if let Some(root) = &self.root {
                root.SetRoot(None::<&IDCompositionVisual>)?;
            }
            self.visual.SetContent(None::<&IUnknown>)?;
            self.composition.Commit()
        })();
        if let Err(error) = result {
            log::warn!("DirectComposition detachment failed: {error}");
        }
    }
}

impl Drop for Attachment {
    fn drop(&mut self) {
        self.detach();
    }
}

fn create_back_buffers(
    device: &D3D12Device,
    swap_chain: &IDXGISwapChain3,
    heap: &windows::Win32::Graphics::Direct3D12::ID3D12DescriptorHeap,
    increment: u32,
) -> RenderResult<Vec<BackBuffer>> {
    let start = unsafe { heap.GetCPUDescriptorHandleForHeapStart() };
    (0..BUFFER_COUNT)
        .map(|index| {
            let resource =
                unsafe { swap_chain.GetBuffer(index) }.map_err(|source| RenderError::Windows {
                    operation: "IDXGISwapChain3::GetBuffer",
                    source,
                })?;
            let rtv = D3D12_CPU_DESCRIPTOR_HANDLE {
                ptr: start.ptr + index as usize * increment as usize,
            };
            unsafe {
                device
                    .inner
                    .device
                    .CreateRenderTargetView(&resource, None, rtv)
            };
            Ok(BackBuffer { resource, rtv })
        })
        .collect()
}

fn validate_size(width: u32, height: u32) -> RenderResult<()> {
    if width == 0 || height == 0 || width > 16_384 || height > 16_384 {
        return Err(RenderError::InvalidSize { width, height });
    }
    Ok(())
}

fn clear_rect(rect: crate::renderer::core::Rect, size: (u32, u32)) -> Option<RECT> {
    let left = rect.left.floor().clamp(0.0, size.0 as f32) as i32;
    let top = rect.top.floor().clamp(0.0, size.1 as f32) as i32;
    let right = rect.right.ceil().clamp(0.0, size.0 as f32) as i32;
    let bottom = rect.bottom.ceil().clamp(0.0, size.1 as f32) as i32;
    (left < right && top < bottom).then_some(RECT {
        left,
        top,
        right,
        bottom,
    })
}

fn transition(
    list: &ID3D12GraphicsCommandList,
    resource: &ID3D12Resource,
    before: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATES,
    after: windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_STATES,
) {
    if before == after {
        return;
    }
    let mut barrier = D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: ManuallyDrop::new(Some(resource.clone())),
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
        ..Default::default()
    };
    unsafe {
        list.ResourceBarrier(std::slice::from_ref(&barrier));
        ManuallyDrop::drop(&mut (*barrier.Anonymous.Transition).pResource);
    }
}
