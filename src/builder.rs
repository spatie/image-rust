use std::{io::Cursor, path::Path};

use image::{
    DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, Rgba,
    codecs::{
        jpeg::JpegEncoder,
        png::{CompressionType, FilterType, PngEncoder},
    },
};
use spatie_image_optimizer::{OptimizerChain, OptimizerChainFactory};

use crate::{BorderType, Error, Fit, ImageExt, Overlay, Position};

/// A consuming fluent builder over [`DynamicImage`]. Operations run in call order.
/// Use [`Self::into_inner`] to continue with other image-processing crates.
#[derive(Debug)]
#[must_use]
pub struct Image {
    inner: DynamicImage,
    quality: u8,
    background: Rgba<u8>,
    optimizer: Option<OptimizerChain>,
}

impl From<DynamicImage> for Image {
    fn from(inner: DynamicImage) -> Self {
        Self {
            inner,
            quality: 85,
            background: Rgba([255, 255, 255, 255]),
            optimizer: None,
        }
    }
}

impl Image {
    /// Decode a local image and apply all eight EXIF orientations, including mirrors.
    /// Decoder allocation limits use the `image` crate defaults. Metadata is not retained.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, Error> {
        Self::decode(ImageReader::open(path)?.with_guessed_format()?)
    }

    /// Decode bytes, guessing their format, and automatically apply EXIF orientation.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        Self::decode(ImageReader::new(Cursor::new(bytes)).with_guessed_format()?)
    }

    fn decode<R: std::io::BufRead + std::io::Seek>(reader: ImageReader<R>) -> Result<Self, Error> {
        let mut decoder = reader.into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut inner = DynamicImage::from_decoder(decoder)?;
        inner.apply_orientation(orientation);
        Ok(inner.into())
    }

    /// Borrow the underlying image, without copying its pixels.
    pub fn inner(&self) -> &DynamicImage {
        &self.inner
    }

    /// Borrow the underlying image mutably for operations from other crates.
    pub fn inner_mut(&mut self) -> &mut DynamicImage {
        &mut self.inner
    }

    /// Return the underlying image, without copying its pixels.
    pub fn into_inner(self) -> DynamicImage {
        self.inner
    }

    /// Set the canvas and JPEG transparency-flattening color. Defaults to opaque white.
    pub fn background(mut self, color: Rgba<u8>) -> Self {
        self.background = color;
        self
    }

    /// Set quality in 1–100 (default 85). JPEG and AVIF use lossy quality;
    /// PNG uses lossless compression effort. Other lossless formats retain all pixels.
    pub fn quality(mut self, quality: u8) -> Result<Self, Error> {
        if !(1..=100).contains(&quality) {
            return Err(Error::InvalidArgument("Quality must be between 1 and 100"));
        }
        self.quality = quality;
        Ok(self)
    }

    /// Fit the image using the current background color.
    pub fn fit(mut self, mode: Fit, width: u32, height: u32) -> Result<Self, Error> {
        self.inner = self.inner.fit(mode, width, height, self.background)?;
        Ok(self)
    }

    /// Crop at one of nine anchors without resizing.
    pub fn crop(mut self, width: u32, height: u32, position: Position) -> Result<Self, Error> {
        self.inner = self.inner.crop_at(width, height, position)?;
        Ok(self)
    }

    /// Crop around a normalized focal point (0–1 on both axes).
    pub fn focal_crop(mut self, width: u32, height: u32, x: f64, y: f64) -> Result<Self, Error> {
        self.inner = self.inner.focal_crop(width, height, x, y)?;
        Ok(self)
    }

    /// Crop to the target aspect ratio around a normalized focal point, then resize.
    pub fn focal_crop_and_resize(
        mut self,
        width: u32,
        height: u32,
        x: f64,
        y: f64,
    ) -> Result<Self, Error> {
        self.inner = self.inner.focal_crop_and_resize(width, height, x, y)?;
        Ok(self)
    }

    /// Resize the canvas, anchoring existing content without scaling it.
    pub fn resize_canvas(
        mut self,
        width: u32,
        height: u32,
        position: Position,
    ) -> Result<Self, Error> {
        self.inner = self
            .inner
            .resize_canvas(width, height, position, self.background)?;
        Ok(self)
    }

    /// Insert a watermark or another image with position, padding and opacity.
    pub fn insert(mut self, overlay: &DynamicImage, options: Overlay) -> Result<Self, Error> {
        self.inner = self.inner.insert(overlay, options)?;
        Ok(self)
    }

    /// Add a border outside, over, or inside the original bounds.
    pub fn border(mut self, width: u32, color: Rgba<u8>, mode: BorderType) -> Result<Self, Error> {
        self.inner = self.inner.border(width, color, mode)?;
        Ok(self)
    }

    /// Apply a sepia color matrix, preserving alpha.
    pub fn sepia(mut self) -> Self {
        self.inner = self.inner.sepia();
        self
    }

    /// Add signed RGB offsets (−255 through 255), preserving alpha.
    pub fn colorize(mut self, red: i16, green: i16, blue: i16) -> Result<Self, Error> {
        self.inner = self.inner.colorize(red, green, blue)?;
        Ok(self)
    }

    /// Average square pixel blocks; block size must be positive.
    pub fn pixelate(mut self, block_size: u32) -> Result<Self, Error> {
        self.inner = self.inner.pixelate(block_size)?;
        Ok(self)
    }

    /// Apply positive gamma; values greater than one brighten the image.
    pub fn gamma(mut self, gamma: f32) -> Result<Self, Error> {
        self.inner = self.inner.gamma(gamma)?;
        Ok(self)
    }

    /// Run the published optimizer crate's default chain after saving.
    /// Its default policy continues after tool errors. Use `optimize_with` for strict errors.
    /// This hook applies to `save` / `save_as`, not in-memory `encode`.
    pub fn optimize(self) -> Self {
        self.optimize_with(OptimizerChainFactory::create())
    }

    /// Use a caller-configured optimizer chain after encoding the saved file.
    /// On optimizer failure, the already-encoded file remains at the requested path.
    pub fn optimize_with(mut self, chain: OptimizerChain) -> Self {
        self.optimizer = Some(chain);
        self
    }

    /// Encode to memory. Optimization is a file hook and is not run here.
    /// WebP is lossless-only. Unsupported codecs return an image encoding error.
    pub fn encode(&self, format: ImageFormat) -> Result<Vec<u8>, Error> {
        crate::geometry::dimensions(self.inner.width(), self.inner.height())?;
        let mut output = Cursor::new(Vec::new());
        match format {
            ImageFormat::Jpeg => {
                let flattened = self
                    .inner
                    .resize_canvas(
                        self.inner.width(),
                        self.inner.height(),
                        Position::Center,
                        self.background,
                    )?
                    .to_rgb8();
                JpegEncoder::new_with_quality(&mut output, self.quality)
                    .encode_image(&flattened)?;
            }
            ImageFormat::Png => {
                let compression = match self.quality {
                    1..=33 => CompressionType::Fast,
                    34..=66 => CompressionType::Default,
                    _ => CompressionType::Best,
                };
                let rgba = self.inner.to_rgba8();
                PngEncoder::new_with_quality(&mut output, compression, FilterType::Adaptive)
                    .write_image(
                        rgba.as_raw(),
                        rgba.width(),
                        rgba.height(),
                        image::ExtendedColorType::Rgba8,
                    )?;
            }
            #[cfg(feature = "avif")]
            ImageFormat::Avif => {
                let rgba = self.inner.to_rgba8();
                image::codecs::avif::AvifEncoder::new_with_speed_quality(
                    &mut output,
                    6,
                    self.quality,
                )
                .write_image(
                    rgba.as_raw(),
                    rgba.width(),
                    rgba.height(),
                    image::ExtendedColorType::Rgba8,
                )?;
            }
            _ => self.inner.write_to(&mut output, format)?,
        }
        Ok(output.into_inner())
    }

    /// Save using the extension to select the format, then run a configured optimizer.
    /// Encoding completes before writing; filesystem writes are not atomic.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), Error> {
        let path = path.as_ref();
        self.save_as(path, ImageFormat::from_path(path)?)
    }

    /// Save with an explicit format, then run a configured optimizer.
    pub fn save_as(&self, path: impl AsRef<Path>, format: ImageFormat) -> Result<(), Error> {
        let path = path.as_ref();
        std::fs::write(path, self.encode(format)?)?;
        if let Some(optimizer) = &self.optimizer {
            optimizer.optimize(path)?;
        }
        Ok(())
    }
}
