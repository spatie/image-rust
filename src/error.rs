/// Invalid manipulation, decoding, encoding, filesystem or optimizer failure.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An input or target dimension is zero.
    #[error("Image dimensions must be nonzero, got {width} by {height}")]
    InvalidDimensions {
        /// Requested width.
        width: u32,
        /// Requested height.
        height: u32,
    },
    /// Quality is outside 1 through 100.
    #[error("Quality must be between 1 and 100, got {0}")]
    InvalidQuality(u8),
    /// A focal coordinate is nonfinite or outside 0 through 1.
    #[error("Focal coordinates must be finite and between 0 and 1, got ({x}, {y})")]
    InvalidFocalPoint {
        /// Horizontal coordinate.
        x: f64,
        /// Vertical coordinate.
        y: f64,
    },
    /// Opacity is nonfinite or outside 0 through 1.
    #[error("Opacity must be finite and between 0 and 1, got {0}")]
    InvalidOpacity(f32),
    /// An RGB offset is outside -255 through 255.
    #[error("Color offsets must be between -255 and 255, got ({red}, {green}, {blue})")]
    InvalidColorOffset {
        /// Red offset.
        red: i16,
        /// Green offset.
        green: i16,
        /// Blue offset.
        blue: i16,
    },
    /// A zero pixel block size was requested.
    #[error("Pixel block size must be nonzero")]
    InvalidBlockSize,
    /// Gamma is nonfinite or not positive.
    #[error("Gamma must be finite and positive, got {0}")]
    InvalidGamma(f32),
    /// Adding the border would overflow a dimension.
    #[error("Border dimensions overflow")]
    BorderOverflow,
    /// An inside border would leave no image content.
    #[error("Border consumes the image")]
    BorderTooWide,
    /// The image codec could not decode or encode the image.
    #[error(transparent)]
    Image(#[from] image::ImageError),
    /// Reading or writing a file failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// The configured optimizer chain returned an error.
    #[error(transparent)]
    Optimize(#[from] spatie_image_optimizer::Error),
}
