#![doc = include_str!("../README.md")]

mod builder;
mod geometry;
mod operations;

pub use builder::Image;
pub use geometry::{BorderType, Fit, Position};
pub use image;
pub use operations::{ImageExt, Overlay};
pub use spatie_image_optimizer;

/// Invalid manipulation, decoding, encoding, filesystem or optimizer failure.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An argument is outside the documented range.
    #[error("{0}")]
    InvalidArgument(&'static str),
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

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
