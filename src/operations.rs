use image::{DynamicImage, Rgba, RgbaImage, imageops::FilterType};

use crate::{BorderType, Error, Fit, Position, geometry};

/// Position and appearance of an inserted image. Padding is measured in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Overlay {
    /// Anchor within the destination image.
    pub position: Position,
    /// Horizontal inward padding from the anchored edge; ignored when centered.
    pub padding_x: u32,
    /// Vertical inward padding from the anchored edge; ignored when centered.
    pub padding_y: u32,
    /// Alpha multiplier in the inclusive range 0–1.
    pub opacity: f32,
}

impl Default for Overlay {
    fn default() -> Self {
        Self {
            position: Position::BottomRight,
            padding_x: 0,
            padding_y: 0,
            opacity: 1.0,
        }
    }
}

/// Image operations directly on the ecosystem's [`DynamicImage`] type.
///
/// Geometry methods reject zero-sized inputs and targets. Canvas, border,
/// insertion and color effects use 8-bit RGBA; resize and crop retain the input
/// pixel type. Operations are performed in encoded channel space, not linear light.
pub trait ImageExt {
    /// Fit into bounds with Lanczos3 resampling and the supplied canvas background.
    fn fit(
        &self,
        mode: Fit,
        width: u32,
        height: u32,
        background: Rgba<u8>,
    ) -> Result<DynamicImage, Error>;
    /// Fit with an explicit resampling filter.
    fn fit_with_filter(
        &self,
        mode: Fit,
        width: u32,
        height: u32,
        background: Rgba<u8>,
        filter: FilterType,
    ) -> Result<DynamicImage, Error>;
    /// Crop at an anchor without resizing. Oversized dimensions are capped to the source.
    fn crop_at(&self, width: u32, height: u32, position: Position) -> Result<DynamicImage, Error>;
    /// Crop around a normalized focal point (0–1 on each axis), clamped to the edges.
    /// Oversized dimensions are capped to the source. Nonfinite coordinates are errors.
    fn focal_crop(&self, width: u32, height: u32, x: f64, y: f64) -> Result<DynamicImage, Error>;
    /// Crop the largest source rectangle with the target aspect ratio around a
    /// normalized focal point (0–1), then resize to the exact target with Lanczos3.
    fn focal_crop_and_resize(
        &self,
        width: u32,
        height: u32,
        x: f64,
        y: f64,
    ) -> Result<DynamicImage, Error>;
    /// Enlarge or crop the canvas without scaling its content, anchored at `position`.
    fn resize_canvas(
        &self,
        width: u32,
        height: u32,
        position: Position,
        background: Rgba<u8>,
    ) -> Result<DynamicImage, Error>;
    /// Composite an image using its alpha channel and the supplied opacity.
    /// Content outside the destination is clipped. Resize the overlay separately if needed.
    fn insert(&self, overlay: &DynamicImage, options: Overlay) -> Result<DynamicImage, Error>;
    /// Add a solid border. A zero width leaves the image unchanged.
    fn border(&self, width: u32, color: Rgba<u8>, mode: BorderType) -> Result<DynamicImage, Error>;
    /// Apply the standard sepia color matrix, preserving alpha.
    fn sepia(&self) -> DynamicImage;
    /// Add signed offsets (−255 through 255) to RGB channels, preserving alpha.
    fn colorize(&self, red: i16, green: i16, blue: i16) -> Result<DynamicImage, Error>;
    /// Replace each square block with its mean RGBA value. Partial edge blocks are included.
    fn pixelate(&self, block_size: u32) -> Result<DynamicImage, Error>;
    /// Apply output = input^(1 / gamma) to RGB channels, preserving alpha.
    /// Gamma must be finite and positive; values greater than one brighten the image.
    fn gamma(&self, gamma: f32) -> Result<DynamicImage, Error>;
}

impl ImageExt for DynamicImage {
    fn fit(
        &self,
        mode: Fit,
        width: u32,
        height: u32,
        background: Rgba<u8>,
    ) -> Result<DynamicImage, Error> {
        self.fit_with_filter(mode, width, height, background, FilterType::Lanczos3)
    }

    fn fit_with_filter(
        &self,
        mode: Fit,
        width: u32,
        height: u32,
        background: Rgba<u8>,
        filter: FilterType,
    ) -> Result<DynamicImage, Error> {
        geometry::dimensions(self.width(), self.height())?;
        geometry::dimensions(width, height)?;
        if mode == Fit::Stretch {
            return Ok(self.resize_exact(width, height, filter));
        }
        if mode == Fit::Crop {
            return Ok(self.resize_to_fill(width, height, filter));
        }
        let (rw, rh) = geometry::contain(
            self.width(),
            self.height(),
            width,
            height,
            matches!(mode, Fit::Contain | Fit::FillMax),
        );
        let resized = self.resize_exact(rw, rh, filter);
        if matches!(mode, Fit::Fill | Fit::FillMax) {
            resized.resize_canvas(width, height, Position::Center, background)
        } else {
            Ok(resized)
        }
    }

    fn crop_at(&self, width: u32, height: u32, position: Position) -> Result<DynamicImage, Error> {
        geometry::dimensions(self.width(), self.height())?;
        geometry::dimensions(width, height)?;
        let (width, height) = (width.min(self.width()), height.min(self.height()));
        let (x, y) = position.offset(
            i64::from(self.width() - width),
            i64::from(self.height() - height),
        );
        Ok(self.crop_imm(x as u32, y as u32, width, height))
    }

    fn focal_crop(&self, width: u32, height: u32, x: f64, y: f64) -> Result<DynamicImage, Error> {
        geometry::dimensions(self.width(), self.height())?;
        geometry::dimensions(width, height)?;
        if !x.is_finite()
            || !y.is_finite()
            || !(0.0..=1.0).contains(&x)
            || !(0.0..=1.0).contains(&y)
        {
            return Err(Error::InvalidArgument(
                "Focal coordinates must be finite and between 0 and 1",
            ));
        }
        let (width, height) = (width.min(self.width()), height.min(self.height()));
        let left = (x * f64::from(self.width()) - f64::from(width) / 2.0)
            .clamp(0.0, f64::from(self.width() - width)) as u32;
        let top = (y * f64::from(self.height()) - f64::from(height) / 2.0)
            .clamp(0.0, f64::from(self.height() - height)) as u32;
        Ok(self.crop_imm(left, top, width, height))
    }

    fn focal_crop_and_resize(
        &self,
        width: u32,
        height: u32,
        x: f64,
        y: f64,
    ) -> Result<DynamicImage, Error> {
        geometry::dimensions(self.width(), self.height())?;
        geometry::dimensions(width, height)?;
        let scale = (f64::from(self.width()) / f64::from(width))
            .min(f64::from(self.height()) / f64::from(height));
        let cw = (f64::from(width) * scale).round().max(1.0) as u32;
        let ch = (f64::from(height) * scale).round().max(1.0) as u32;
        Ok(self
            .focal_crop(cw, ch, x, y)?
            .resize_exact(width, height, FilterType::Lanczos3))
    }

    fn resize_canvas(
        &self,
        width: u32,
        height: u32,
        position: Position,
        background: Rgba<u8>,
    ) -> Result<DynamicImage, Error> {
        geometry::dimensions(self.width(), self.height())?;
        geometry::dimensions(width, height)?;
        let mut canvas = RgbaImage::from_pixel(width, height, background);
        let (x, y) = position.offset(
            i64::from(width) - i64::from(self.width()),
            i64::from(height) - i64::from(self.height()),
        );
        image::imageops::overlay(&mut canvas, &self.to_rgba8(), x, y);
        Ok(canvas.into())
    }

    fn insert(&self, overlay: &DynamicImage, options: Overlay) -> Result<DynamicImage, Error> {
        geometry::dimensions(self.width(), self.height())?;
        geometry::dimensions(overlay.width(), overlay.height())?;
        if !options.opacity.is_finite() || !(0.0..=1.0).contains(&options.opacity) {
            return Err(Error::InvalidArgument(
                "Opacity must be finite and between 0 and 1",
            ));
        }
        let mut base = self.to_rgba8();
        let mut top = overlay.to_rgba8();
        for pixel in top.pixels_mut() {
            pixel[3] = (f32::from(pixel[3]) * options.opacity).round() as u8;
        }
        let (mut x, mut y) = options.position.offset(
            i64::from(self.width()) - i64::from(top.width()),
            i64::from(self.height()) - i64::from(top.height()),
        );
        match options.position {
            Position::TopLeft | Position::Left | Position::BottomLeft => {
                x += i64::from(options.padding_x)
            }
            Position::TopRight | Position::Right | Position::BottomRight => {
                x -= i64::from(options.padding_x)
            }
            _ => {}
        }
        match options.position {
            Position::TopLeft | Position::Top | Position::TopRight => {
                y += i64::from(options.padding_y)
            }
            Position::BottomLeft | Position::Bottom | Position::BottomRight => {
                y -= i64::from(options.padding_y)
            }
            _ => {}
        }
        image::imageops::overlay(&mut base, &top, x, y);
        Ok(base.into())
    }

    fn border(&self, width: u32, color: Rgba<u8>, mode: BorderType) -> Result<DynamicImage, Error> {
        geometry::dimensions(self.width(), self.height())?;
        if width == 0 {
            return Ok(self.clone());
        }
        let double = width
            .checked_mul(2)
            .ok_or(Error::InvalidArgument("Border dimensions overflow"))?;
        match mode {
            BorderType::Expand => {
                let w = self
                    .width()
                    .checked_add(double)
                    .ok_or(Error::InvalidArgument("Border dimensions overflow"))?;
                let h = self
                    .height()
                    .checked_add(double)
                    .ok_or(Error::InvalidArgument("Border dimensions overflow"))?;
                self.resize_canvas(w, h, Position::Center, color)
            }
            BorderType::Shrink => {
                let w = self
                    .width()
                    .checked_sub(double)
                    .filter(|&v| v > 0)
                    .ok_or(Error::InvalidArgument("Border consumes the image width"))?;
                let h = self
                    .height()
                    .checked_sub(double)
                    .filter(|&v| v > 0)
                    .ok_or(Error::InvalidArgument("Border consumes the image height"))?;
                self.resize_exact(w, h, FilterType::Lanczos3).resize_canvas(
                    self.width(),
                    self.height(),
                    Position::Center,
                    color,
                )
            }
            BorderType::Overlay => {
                let mut output = self.to_rgba8();
                for (x, y, pixel) in output.enumerate_pixels_mut() {
                    if x < width
                        || y < width
                        || x >= self.width().saturating_sub(width)
                        || y >= self.height().saturating_sub(width)
                    {
                        *pixel = color;
                    }
                }
                Ok(output.into())
            }
        }
    }

    fn sepia(&self) -> DynamicImage {
        let mut output = self.to_rgba8();
        for pixel in output.pixels_mut() {
            let [r, g, b, a] = pixel.0;
            let (r, g, b) = (f32::from(r), f32::from(g), f32::from(b));
            *pixel = Rgba([
                (0.393 * r + 0.769 * g + 0.189 * b).round().min(255.0) as u8,
                (0.349 * r + 0.686 * g + 0.168 * b).round().min(255.0) as u8,
                (0.272 * r + 0.534 * g + 0.131 * b).round().min(255.0) as u8,
                a,
            ]);
        }
        output.into()
    }

    fn colorize(&self, red: i16, green: i16, blue: i16) -> Result<DynamicImage, Error> {
        if [red, green, blue].iter().any(|v| !(-255..=255).contains(v)) {
            return Err(Error::InvalidArgument(
                "Color offsets must be between -255 and 255",
            ));
        }
        let mut output = self.to_rgba8();
        for pixel in output.pixels_mut() {
            for (channel, offset) in pixel.0[..3].iter_mut().zip([red, green, blue]) {
                *channel = (i16::from(*channel) + offset).clamp(0, 255) as u8;
            }
        }
        Ok(output.into())
    }

    fn pixelate(&self, block_size: u32) -> Result<DynamicImage, Error> {
        geometry::dimensions(self.width(), self.height())?;
        if block_size == 0 {
            return Err(Error::InvalidArgument("Pixel block size must be nonzero"));
        }
        let mut output = self.to_rgba8();
        for y in (0..self.height()).step_by(block_size as usize) {
            for x in (0..self.width()).step_by(block_size as usize) {
                let end_x = x.saturating_add(block_size).min(self.width());
                let end_y = y.saturating_add(block_size).min(self.height());
                let mut sums = [0_u64; 4];
                for py in y..end_y {
                    for px in x..end_x {
                        for (sum, value) in sums.iter_mut().zip(output.get_pixel(px, py).0) {
                            *sum += u64::from(value);
                        }
                    }
                }
                let count = u64::from(end_x - x) * u64::from(end_y - y);
                let mean = Rgba(sums.map(|sum| (sum / count) as u8));
                for py in y..end_y {
                    for px in x..end_x {
                        output.put_pixel(px, py, mean);
                    }
                }
            }
        }
        Ok(output.into())
    }

    fn gamma(&self, gamma: f32) -> Result<DynamicImage, Error> {
        if !gamma.is_finite() || gamma <= 0.0 {
            return Err(Error::InvalidArgument("Gamma must be finite and positive"));
        }
        let lut: [u8; 256] = std::array::from_fn(|v| {
            ((v as f64 / 255.0).powf(1.0 / f64::from(gamma)) * 255.0).round() as u8
        });
        let mut output = self.to_rgba8();
        for pixel in output.pixels_mut() {
            for channel in &mut pixel.0[..3] {
                *channel = lut[usize::from(*channel)];
            }
        }
        Ok(output.into())
    }
}
