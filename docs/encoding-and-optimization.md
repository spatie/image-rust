---
title: Encoding and optimization
weight: 5
---

## Loading and orientation

`Image::load(path)` guesses the image format from its bytes. `Image::from_bytes(bytes)` accepts an in-memory image. Both apply EXIF orientation, including mirrored orientations, before returning. Invalid images and IO failures return `Error`. `Image::from(DynamicImage)` uses the supplied pixels as-is.

These are single-image operations. Animated formats load a single frame; animation and metadata such as EXIF and ICC profiles are not preserved on output.

Decoding uses the `image` crate's default allocation limits. If you need custom decoder limits, decode with your own `ImageReader` and construct `Image` from the result. Output transformations allocate their requested dimensions; there is no package-wide output pixel limit. Validate dimensions and memory budgets before processing untrusted requests. Work on a separate thread or blocking pool when using this synchronous API in an async application.

## Quality and formats

`quality(1..=100)` defaults to 85. The setting has a format-specific meaning:

- JPEG uses the setting directly as lossy quality. Transparency is composited over the configured background, white by default, then converted to RGB. Use an opaque background for predictable flattening.
- AVIF uses lossy quality with encoder speed 6 and requires the `avif` feature.
- PNG is always lossless. Quality 1–33 selects fast compression, 34–66 selects default compression, and 67–100 selects best compression. All three retain identical pixels.
- WebP is lossless-only. GIF, TIFF, BMP and WebP use their normal encoder settings; this quality setting does not change them. GIF may quantize colors to its palette.

`save(path)` chooses the format from the extension. `save_as(path, format)` selects it explicitly. `encode(format)` returns a `Vec<u8>` and never invokes file optimizers. Unsupported encoders return an error. Encoding completes before file writing begins, but a filesystem write failure can leave a partial file; saving does not promise atomic replacement.

```rust
# fn main() -> Result<(), spatie_image::Error> {
use image::ImageFormat;
use spatie_image::Image;
# let pixels = image::DynamicImage::new_rgb8(40, 30);

let png = Image::from(pixels).quality(90)?.encode(ImageFormat::Png)?;
let loaded = Image::from_bytes(&png)?;
# assert_eq!((loaded.inner().width(), loaded.inner().height()), (40, 30));
# Ok(())
# }
```

## Optimizing saved files

Calling `.optimize()` installs the default chain from [`spatie-image-optimizer`](https://docs.rs/spatie-image-optimizer). The chain runs after the encoded output has been saved. Install the tools you want to use on `PATH`; each tool handles only its supported formats. The default chain continues after optimizer errors, including missing tools. It does not guarantee the file becomes smaller.

Use `.optimize_with(chain)` to configure tools, timeouts, logging, safe output or strict errors. Strict optimizer errors propagate as `Error::Optimize`, and the encoded file already exists at the output path. Safe output protects the optimizer stage, not the preceding save.

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use spatie_image::Image;
use spatie_image::spatie_image_optimizer::OptimizerChain;
# let directory = tempfile::tempdir()?;
# let output = directory.path().join("output.png");
# let pixels = image::DynamicImage::new_rgb8(40, 30);

// An empty chain is useful when the application selects optimizers later.
let chain = OptimizerChain::new().throws(true);
Image::from(pixels).optimize_with(chain).save(&output)?;
# assert_eq!(image::image_dimensions(&output)?, (40, 30));
# Ok(())
# }
```

The supplied optimizer supports JPEG (`jpegoptim`), PNG (`pngquant`, `optipng`), GIF (`gifsicle`), WebP (`cwebp`) and AVIF (`avifdec`, `avifenc`). Its SVG optimizer requires SVGO and Node.js, but this image-processing crate does not rasterize SVG. Consult the optimizer crate's installation guide for each tool's platform requirements.
