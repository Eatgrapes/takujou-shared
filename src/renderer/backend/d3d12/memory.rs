use std::sync::Mutex;

use gpu_allocator::d3d12::{Allocator, AllocatorCreateDesc, ID3D12DeviceVersion};
use windows::Win32::Graphics::Direct3D12::ID3D12Device;

use crate::renderer::error::{RenderError, RenderResult};

pub(crate) struct MemoryAllocator {
    pub(crate) _allocator: Mutex<Allocator>,
}

impl MemoryAllocator {
    pub(crate) fn new(device: &ID3D12Device) -> RenderResult<Self> {
        let allocator = Allocator::new(&AllocatorCreateDesc {
            device: ID3D12DeviceVersion::Device(device.clone()),
            debug_settings: Default::default(),
            allocation_sizes: Default::default(),
        })
        .map_err(|error| RenderError::Allocation(error.to_string()))?;
        Ok(Self {
            _allocator: Mutex::new(allocator),
        })
    }
}
