# Manipulate images with an expressive API

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-image.svg?style=flat-square)](https://crates.io/crates/spatie-image)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/image-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/image-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/image-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-image.svg?style=flat-square)](https://crates.io/crates/spatie-image)

Resize, crop, watermark and encode images with a fluent API.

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

## Support us

[<img src="https://spatie.be/github-ad-image/image-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/image-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/image-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-image
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [The image contributors](https://github.com/image-rs/image/graphs/contributors)
- [All contributors](https://github.com/spatie/image-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/image-rust/blob/main/LICENSE.md).
