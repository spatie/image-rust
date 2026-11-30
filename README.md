# Manipulate images with an expressive API

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-image.svg?style=flat-square)](https://crates.io/crates/spatie-image)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/image-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/image-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/image-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-image.svg?style=flat-square)](https://crates.io/crates/spatie-image)

Resize, crop, watermark and encode images in Rust. This crate builds on [`image`](https://crates.io/crates/image), adding a fluent `Image` builder and `ImageExt` methods on `DynamicImage`. Use the same pixels with `imageproc`, `fast_image_resize` or your own processing code.

## Support us

[<img src="https://spatie.be/github-ad-image/image-rust.jpg" alt="Support Spatie's open source work" width="419px" />](https://spatie.be/github-ad-click/image-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Installation

Requires Rust 1.89 or newer.

```sh
cargo add spatie-image
```

## Usage

```rust
# fn main() -> Result<(), Box<dyn std::error::Error>> {
# let directory = tempfile::tempdir()?;
# let input = directory.path().join("photo.jpg");
# let output = directory.path().join("thumbnail.jpg");
# image::DynamicImage::new_rgb8(800, 400).save(&input)?;
use spatie_image::{Image, Fit};

Image::load(&input)?
    .fit(Fit::Crop, 400, 400)?
    .quality(85)?
    .save(&output)?;
# assert_eq!(image::image_dimensions(&output)?, (400, 400));
# Ok(())
# }
```

Or work directly on an existing image:

```rust
# fn main() -> Result<(), spatie_image::Error> {
use spatie_image::{ImageExt, Position};
# let pixels = image::DynamicImage::new_rgb8(800, 400);

let cropped = pixels.focal_crop_and_resize(300, 200, 0.75, 0.4)?;
let thumbnail = cropped.crop_at(100, 100, Position::Center)?;
# assert_eq!((thumbnail.width(), thumbnail.height()), (100, 100));
# Ok(())
# }
```

`Image::load` and `Image::from_bytes` apply EXIF orientation automatically, including mirrored orientations. Focal coordinates always use 0–1 on both axes. `Image::from(pixels)` and `into_inner()` transfer an existing `DynamicImage` without copying its pixels.

The six fit modes cover bounding-box resizing, exact-size canvases and cropping. `FillMax` and `Contain` allow upscaling; `Fill` and `Max` do not. Canvas and JPEG backgrounds default to white.

Enable the `avif` feature for AVIF encoding. WebP encoding is lossless. Quality defaults to 85 and controls lossy JPEG/AVIF quality or lossless PNG compression effort; formats without a quality control retain their normal encoder behavior.

Call `.optimize()` before saving to run [`spatie-image-optimizer`](https://crates.io/crates/spatie-image-optimizer) on the encoded file. Install the native tools you want to use. Use `.optimize_with(chain)` to supply strict failure handling or custom optimizers. In-memory `.encode()` does not run file optimizers.

See the [usage guide](https://github.com/spatie/image-rust/blob/main/docs/usage.md).

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

See [all quality checks](https://github.com/spatie/image-rust/blob/main/docs/testing.md). The README and Markdown guides are tested by rustdoc, including setup on hidden `# ` lines.

## Changelog

See [CHANGELOG.md](https://github.com/spatie/image-rust/blob/main/CHANGELOG.md).

## Contributing

See [CONTRIBUTING.md](https://github.com/spatie/image-rust/blob/main/CONTRIBUTING.md) and the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

Using an AI coding agent? Load Apollo's [rust-best-practices skill](https://github.com/apollographql/skills/tree/main/skills/rust-best-practices) when writing or reviewing code in this package.

## Security Vulnerabilities

Report vulnerabilities privately using the instructions in [SECURITY.md](https://github.com/spatie/image-rust/blob/main/SECURITY.md).

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [The image contributors](https://github.com/image-rs/image/graphs/contributors)
- [All contributors](https://github.com/spatie/image-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/image-rust/blob/main/LICENSE.md).
