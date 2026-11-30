use crate::Error;

/// How an image fits into a target rectangle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fit {
    /// Fit inside the bounds without upscaling; output may be smaller than the bounds.
    Max,
    /// Like Max, centered on a canvas of the exact requested size.
    Fill,
    /// Like Contain, centered on an exact-size canvas. Allows upscaling.
    FillMax,
    /// Fit inside the bounds, preserving aspect ratio and allowing upscaling.
    Contain,
    /// Cover the bounds, then center-crop to the exact requested size.
    Crop,
    /// Resize to the exact dimensions, ignoring aspect ratio.
    Stretch,
}

/// Anchor for cropping, canvases and overlays.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Position {
    /// Top left corner.
    TopLeft,
    /// Top center.
    Top,
    /// Top right corner.
    TopRight,
    /// Center left.
    Left,
    /// Center on both axes.
    #[default]
    Center,
    /// Center right.
    Right,
    /// Bottom left corner.
    BottomLeft,
    /// Bottom center.
    Bottom,
    /// Bottom right corner.
    BottomRight,
}

impl Position {
    pub(crate) fn offset(self, width: i64, height: i64) -> (i64, i64) {
        let x = match self {
            Self::TopLeft | Self::Left | Self::BottomLeft => 0,
            Self::Top | Self::Center | Self::Bottom => width / 2,
            Self::TopRight | Self::Right | Self::BottomRight => width,
        };
        let y = match self {
            Self::TopLeft | Self::Top | Self::TopRight => 0,
            Self::Left | Self::Center | Self::Right => height / 2,
            Self::BottomLeft | Self::Bottom | Self::BottomRight => height,
        };
        (x, y)
    }
}

/// Placement of a border relative to the image bounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BorderType {
    /// Add pixels around the image; output dimensions grow by twice the border width.
    Expand,
    /// Paint over the image edges without changing dimensions.
    Overlay,
    /// Resize the image to leave room for the border inside the original dimensions.
    Shrink,
}

pub(crate) fn dimensions(width: u32, height: u32) -> Result<(), Error> {
    if width == 0 || height == 0 {
        return Err(Error::InvalidArgument("Image dimensions must be nonzero"));
    }
    Ok(())
}

pub(crate) fn contain(sw: u32, sh: u32, width: u32, height: u32, upscale: bool) -> (u32, u32) {
    let mut ratio = (f64::from(width) / f64::from(sw)).min(f64::from(height) / f64::from(sh));
    if !upscale {
        ratio = ratio.min(1.0);
    }
    (
        (f64::from(sw) * ratio).round().clamp(1.0, f64::from(width)) as u32,
        (f64::from(sh) * ratio)
            .round()
            .clamp(1.0, f64::from(height)) as u32,
    )
}
