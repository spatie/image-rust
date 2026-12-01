---
title: Usage
weight: 4
---

## Fit modes

`Image` consumes itself as you chain operations. Each manipulation runs immediately, in call order. Fallible methods return `Result<Image, Error>`, so keep the returned builder and use `?` to propagate errors.

```rust
# fn main() -> Result<(), spatie_image::Error> {
use spatie_image::{Fit, Image};
use image::{DynamicImage, Rgba};

let thumbnail = Image::from(DynamicImage::new_rgb8(800, 400))
    .background(Rgba([240, 240, 240, 255]))
    .fit(Fit::Fill, 300, 300)?
    .into_inner();
# assert_eq!((thumbnail.width(), thumbnail.height()), (300, 300));
# Ok(())
# }
```

- `Max` preserves aspect ratio within the bounds and never upscales.
- `Contain` preserves aspect ratio within the bounds and allows upscaling.
- `Fill` centers a `Max` result on a canvas of the requested size.
- `FillMax` centers a `Contain` result on a canvas of the requested size. It does upscale.
- `Crop` scales to cover the bounds and crops the excess from the center.
- `Stretch` uses the exact dimensions without preserving aspect ratio.

Aspect-derived dimensions round to the nearest pixel, with a minimum of one. Resizing uses Lanczos3. `ImageExt::fit_with_filter` accepts another `image::imageops::FilterType`.

## Anchored and focal cropping

`Position` has nine anchors, from `TopLeft` to `BottomRight`. `crop_at` on `DynamicImage`, or `crop` on the builder, crops without resizing and caps oversized crop dimensions to the source.

Both focal operations use normalized coordinates between 0 and 1. `(0, 0)` is the top left, `(0.5, 0.5)` is the center, and `(1, 1)` is the bottom right. The crop moves inward at an edge to stay inside the source. Coordinates outside the range, including NaN and infinity, return an error.

```rust
# fn main() -> Result<(), spatie_image::Error> {
use spatie_image::{ImageExt, Position};
# let source = image::DynamicImage::new_rgba8(800, 400);

let corner = source.crop_at(100, 80, Position::BottomRight)?;
let detail = source.focal_crop(200, 100, 0.8, 0.3)?;
let portrait = source.focal_crop_and_resize(100, 150, 0.8, 0.3)?;
# assert_eq!((corner.width(), corner.height()), (100, 80));
# assert_eq!((detail.width(), detail.height()), (200, 100));
# assert_eq!((portrait.width(), portrait.height()), (100, 150));
# Ok(())
# }
```

`focal_crop` keeps source pixels at their original size. `focal_crop_and_resize` first selects the largest source rectangle with the target aspect ratio, then resizes to the target. It may upscale.

## Watermarks and inserted images

Insert any `DynamicImage`. Resize it separately when needed. Padding is in pixels, measured inward from the anchored edge; the centered axis ignores padding. Opacity multiplies the overlay's existing alpha. Oversized or out-of-bounds content is clipped.

```rust
# fn main() -> Result<(), spatie_image::Error> {
use spatie_image::{ImageExt, Overlay, Position};
# let source = image::DynamicImage::new_rgb8(800, 400);
# let logo = image::DynamicImage::new_rgba8(60, 30);

let marked = source.insert(&logo, Overlay {
    position: Position::BottomRight,
    padding_x: 16,
    padding_y: 24,
    opacity: 0.65,
})?;
# assert_eq!((marked.width(), marked.height()), (800, 400));
# Ok(())
# }
```

## Canvas and borders

`resize_canvas` changes the canvas without scaling content. Its anchor determines which edges remain fixed when enlarging or cropping. The builder uses its configured background; extension methods take an explicit RGBA color.

Borders have three modes. `Expand` adds pixels outside the image. `Overlay` paints over the existing edges. `Shrink` resizes the content into the original dimensions minus twice the border width on each axis, then adds the border inside the original dimensions. It returns an error when no content area remains.

```rust
# fn main() -> Result<(), spatie_image::Error> {
use image::Rgba;
use spatie_image::{BorderType, ImageExt, Position};
# let source = image::DynamicImage::new_rgb8(100, 80);

let framed = source.border(8, Rgba([20, 20, 20, 255]), BorderType::Expand)?;
let canvas = framed.resize_canvas(200, 200, Position::Center, Rgba([0, 0, 0, 0]))?;
# assert_eq!((framed.width(), framed.height()), (116, 96));
# assert_eq!((canvas.width(), canvas.height()), (200, 200));
# Ok(())
# }
```

## Color effects

- `sepia()` applies the standard sepia matrix.
- `colorize(red, green, blue)` adds signed channel offsets between −255 and 255, clamping at 0 and 255.
- `gamma(value)` computes output = input^(1 / value) on normalized RGB channels. Values above one brighten; values below one darken. Gamma must be finite and positive.
- `pixelate(block_size)` replaces each block with the mean of its RGBA channels, including partial edge blocks. The block size must be nonzero.

Sepia, colorize and gamma preserve alpha. These operations, compositing, canvas resizing, borders and PNG/AVIF encoding use 8-bit RGBA. Cropping and resizing preserve the source's pixel type. Operations work on encoded channel values rather than in linear light; no ICC conversion is performed.

```rust
# fn main() -> Result<(), spatie_image::Error> {
use spatie_image::Image;
# let pixels = image::DynamicImage::new_rgba8(32, 32);

let processed = Image::from(pixels)
    .sepia()
    .colorize(10, 0, -10)?
    .gamma(1.2)?
    .pixelate(4)?
    .into_inner();
# assert_eq!((processed.width(), processed.height()), (32, 32));
# Ok(())
# }
```

## Combining with other crates

The public `image` re-export is the same crate used by the builder. `ImageExt` is implemented directly on `DynamicImage`. Use `Image::from(pixels)` and `into_inner()` to transfer ownership without copying, or `inner()` and `inner_mut()` to borrow the pixels. Native operations such as `blur`, `unsharpen`, `rotate90`, `fliph`, `grayscale` and `brighten` remain available on `DynamicImage`. Use its image buffers directly with `imageproc` or `fast_image_resize`.

```rust
# fn main() -> Result<(), spatie_image::Error> {
use spatie_image::{Image, Fit};
# let pixels = image::DynamicImage::new_rgb8(100, 80);

let mut image = Image::from(pixels).fit(Fit::Max, 50, 50)?;
*image.inner_mut() = image.inner().blur(1.5).rotate90();
let pixels = image.into_inner();
# assert_eq!((pixels.width(), pixels.height()), (40, 50));
# Ok(())
# }
```

## Handling invalid manipulations

- Fallible operations return `Result<_, Error>` without changing the source pixels.
- Match validation variants such as `InvalidDimensions`, `InvalidQuality`, `InvalidFocalPoint` and `InvalidOpacity`. They retain the rejected values; messages are for display, not parsing.
- `InvalidColorOffset`, `InvalidBlockSize` and `InvalidGamma` identify invalid effects.
- `BorderOverflow` means the dimensions overflow. `BorderTooWide` means an inside border leaves no content.
- `Image`, `Io` and `Optimize` retain the underlying codec, filesystem or optimizer error as their source.

```rust
use spatie_image::{Error, Image};
# let pixels = image::DynamicImage::new_rgb8(10, 6);

let result = Image::from(pixels).quality(101);
assert!(matches!(result, Err(Error::InvalidQuality(101))));
```
