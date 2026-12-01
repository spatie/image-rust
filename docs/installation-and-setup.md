---
title: Installation
weight: 3
---

Requires Rust 1.89 or newer. Install Rust using [rustup](https://rustup.rs/).

Add it to your application:

```sh
cargo add spatie-image
```

JPEG, PNG, WebP, GIF, TIFF and BMP support are enabled. Enable AVIF encoding when needed:

```toml
[dependencies]
spatie-image = { version = "1.0.1", features = ["avif"] }
```

AVIF decoding is not enabled by this feature. WebP encoding is lossless-only. HEIC is not supported. Additional codecs can be enabled through a direct `image` dependency with the relevant features.

Image manipulation itself needs no native image-processing tools. The optional `.optimize()` save hook uses tools installed on `PATH`, such as `jpegoptim`, `pngquant`, `optipng`, `gifsicle` and `cwebp`. See [encoding and optimization](encoding-and-optimization.md) for failure handling and tool requirements.

## Upgrading from 1.0.0

`Error::InvalidArgument` has been replaced by typed validation variants that retain rejected values. Match `InvalidQuality`, `InvalidDimensions`, `InvalidFocalPoint`, `InvalidOpacity`, `InvalidColorOffset`, `InvalidBlockSize`, `InvalidGamma`, `BorderOverflow` or `BorderTooWide` as appropriate. See [handling invalid manipulations](usage.md#handling-invalid-manipulations).

The save hook and public optimizer re-export now use `spatie-image-optimizer` 1.0.3 or newer. Update direct optimizer dependencies to `"1.0.3"` so custom chains use the same types. Optimizer failures retain typed errors rather than strings, and `get_optimizers()` returns an iterator. The `Optimizer` trait and `optimize_with` workflow keep their signatures.
