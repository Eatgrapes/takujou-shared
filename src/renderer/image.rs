/// An image handle owned by the renderer.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ImageId(pub(crate) u64);

/// Image input accepted by the upload pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageSource {
    /// Raw premultiplied BGRA8 pixels.
    Bgra8 {
        /// Image width.
        width: u32,
        /// Image height.
        height: u32,
        /// Row-major pixel data.
        pixels: Vec<u8>,
    },
}
