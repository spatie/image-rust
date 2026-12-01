#![doc = include_str!("../README.md")]

mod builder;
mod error;
mod geometry;
mod operations;

pub use builder::Image;
pub use error::Error;
pub use geometry::{BorderType, Fit, Position};
pub use image;
pub use operations::{ImageExt, Overlay};
pub use spatie_image_optimizer;

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
