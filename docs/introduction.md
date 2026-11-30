---
title: Introduction
weight: 1
---

Manipulate images with an expressive API in Rust. `spatie-image` adds fit modes, focal cropping, watermarks, canvas operations and color effects to the `image` crate's types.

```rust
# fn main() -> Result<(), spatie_image::Error> {
use spatie_image::{Fit, Image};
# let pixels = image::DynamicImage::new_rgb8(800, 400);

let thumbnail = Image::from(pixels)
    .fit(Fit::Crop, 200, 200)?
    .into_inner();
# assert_eq!((thumbnail.width(), thumbnail.height()), (200, 200));
# Ok(())
# }
```

The fluent builder runs operations in order and exposes its underlying `DynamicImage`. Extension methods work directly on existing images, so you can combine them with other image-processing crates.

Loading automatically corrects EXIF orientation. Saving supports encoder quality settings and an optional optimization pass through the published `spatie-image-optimizer` crate.

Continue with [installation](installation-and-setup.md), [usage](usage.md), and [encoding and optimization](encoding-and-optimization.md).
