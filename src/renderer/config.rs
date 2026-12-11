use std::time::Duration;

/// GPU adapter selection policy.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AdapterPreference {
    /// Prefer the adapter marked as high performance by DXGI.
    #[default]
    HighPerformance,
    /// Select the first usable hardware adapter.
    FirstHardware,
}

/// Presentation behavior for a window target.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum PresentMode {
    /// Present on the display refresh interval.
    #[default]
    Vsync,
    /// Allow tearing when the swap chain and system support it.
    Immediate,
}

/// Device and renderer configuration.
#[derive(Clone, Debug)]
pub struct RendererOptions {
    /// Adapter selection policy.
    pub adapter_preference: AdapterPreference,
    /// Enables the D3D12 debug layer when it is installed.
    pub enable_debug_layer: bool,
    /// Number of frame contexts retained by each target.
    pub frames_in_flight: u32,
    /// Maximum time a submission may make no fence progress before it is reported as stalled.
    pub submission_stall_timeout: Duration,
}

impl Default for RendererOptions {
    fn default() -> Self {
        Self {
            adapter_preference: AdapterPreference::HighPerformance,
            enable_debug_layer: cfg!(debug_assertions),
            frames_in_flight: 2,
            submission_stall_timeout: Duration::from_secs(3),
        }
    }
}

/// Window target configuration.
#[derive(Clone, Debug)]
pub struct TargetOptions {
    /// Initial target size in physical pixels.
    pub size: (u32, u32),
    /// Swap-chain presentation mode.
    pub present_mode: PresentMode,
    /// Use premultiplied alpha for composition surfaces.
    pub premultiplied_alpha: bool,
}

impl Default for TargetOptions {
    fn default() -> Self {
        Self {
            size: (1, 1),
            present_mode: PresentMode::Vsync,
            premultiplied_alpha: true,
        }
    }
}
