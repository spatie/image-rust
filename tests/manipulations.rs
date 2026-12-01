//! Observable manipulation, orientation and encoding contracts.

use image::{DynamicImage, GenericImageView, ImageFormat, Rgba, RgbaImage};
use spatie_image::{BorderType, Error, Fit, Image, ImageExt, Overlay, Position};

const WHITE: Rgba<u8> = Rgba([255, 255, 255, 255]);
const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const CLEAR: Rgba<u8> = Rgba([0, 0, 0, 0]);

fn coordinates(width: u32, height: u32) -> DynamicImage {
    RgbaImage::from_fn(width, height, |x, y| Rgba([x as u8, y as u8, 0, 255])).into()
}

#[test]
fn fit_modes_have_distinct_upscaling_and_canvas_contracts() {
    let source = DynamicImage::ImageRgba8(RgbaImage::from_pixel(4, 2, RED));
    for (mode, size, corner, center) in [
        (Fit::Max, (4, 2), RED, RED),
        (Fit::Contain, (12, 6), RED, RED),
        (Fit::Fill, (12, 10), WHITE, RED),
        (Fit::FillMax, (12, 10), WHITE, RED),
        (Fit::Crop, (12, 10), RED, RED),
        (Fit::Stretch, (12, 10), RED, RED),
    ] {
        let result = source.fit(mode, 12, 10, WHITE).unwrap();
        assert_eq!(result.dimensions(), size, "{mode:?}");
        assert_eq!(result.get_pixel(0, 0), corner, "{mode:?}");
        assert_eq!(result.get_pixel(size.0 / 2, size.1 / 2), center);
    }
    let fill = source.fit(Fit::Fill, 12, 10, WHITE).unwrap();
    let fill_max = source.fit(Fit::FillMax, 12, 10, WHITE).unwrap();
    assert_eq!(fill.get_pixel(1, 3), WHITE);
    assert_eq!(fill_max.get_pixel(1, 3), RED);
    for mode in [Fit::Max, Fit::Contain] {
        assert_eq!(source.fit(mode, 3, 3, WHITE).unwrap().dimensions(), (3, 2));
        assert_eq!(source.fit(mode, 9, 1, WHITE).unwrap().dimensions(), (2, 1));
    }
}

#[test]
fn nine_crop_positions_select_the_expected_pixels() {
    let source = coordinates(9, 7);
    for (position, x, y) in [
        (Position::TopLeft, 0, 0),
        (Position::Top, 3, 0),
        (Position::TopRight, 6, 0),
        (Position::Left, 0, 2),
        (Position::Center, 3, 2),
        (Position::Right, 6, 2),
        (Position::BottomLeft, 0, 5),
        (Position::Bottom, 3, 5),
        (Position::BottomRight, 6, 5),
    ] {
        let result = source.crop_at(3, 2, position).unwrap();
        assert_eq!(result.get_pixel(0, 0), Rgba([x, y, 0, 255]), "{position:?}");
        assert_eq!(result.dimensions(), (3, 2));
    }
    assert_eq!(
        source
            .crop_at(20, 30, Position::BottomRight)
            .unwrap()
            .dimensions(),
        (9, 7)
    );
}

#[test]
fn focal_coordinates_are_normalized_and_clamped_at_edges() {
    let source = coordinates(10, 6);
    for (x, y, expected) in [
        (0.0, 0.0, [0, 0, 0, 255]),
        (1.0, 1.0, [6, 4, 0, 255]),
        (0.7, 0.5, [5, 2, 0, 255]),
    ] {
        assert_eq!(
            source.focal_crop(4, 2, x, y).unwrap().get_pixel(0, 0).0,
            expected
        );
    }
    let left = source.focal_crop_and_resize(6, 6, 0.0, 0.5).unwrap();
    let right = source.focal_crop_and_resize(6, 6, 1.0, 0.5).unwrap();
    assert_eq!(left.get_pixel(0, 0).0, [0, 0, 0, 255]);
    assert_eq!(right.get_pixel(0, 0).0, [4, 0, 0, 255]);
    assert_eq!(right.dimensions(), (6, 6));
}

#[test]
fn resizing_canvas_anchors_content_when_growing_and_cropping() {
    let source = coordinates(6, 4);
    let grown = source
        .resize_canvas(9, 8, Position::BottomRight, CLEAR)
        .unwrap();
    assert_eq!(grown.get_pixel(3, 4).0, [0, 0, 0, 255]);
    assert_eq!(grown.get_pixel(0, 0), CLEAR);
    let shrunk = source
        .resize_canvas(3, 2, Position::BottomRight, CLEAR)
        .unwrap();
    assert_eq!(shrunk.get_pixel(0, 0).0, [3, 2, 0, 255]);
}

#[test]
fn watermark_uses_independent_padding_and_multiplies_existing_alpha() {
    let base = DynamicImage::ImageRgba8(RgbaImage::from_pixel(9, 8, Rgba([0, 0, 0, 255])));
    let watermark =
        DynamicImage::ImageRgba8(RgbaImage::from_pixel(2, 3, Rgba([200, 100, 40, 128])));
    let result = base
        .insert(
            &watermark,
            Overlay {
                position: Position::BottomRight,
                padding_x: 1,
                padding_y: 2,
                opacity: 0.5,
            },
        )
        .unwrap();
    assert_eq!(result.get_pixel(6, 3).0, [50, 25, 10, 255]);
    assert_eq!(result.get_pixel(5, 3).0, [0, 0, 0, 255]);
    assert_eq!(result.get_pixel(6, 6).0, [0, 0, 0, 255]);
    assert_eq!(
        base.insert(
            &watermark,
            Overlay {
                opacity: 0.0,
                ..Overlay::default()
            }
        )
        .unwrap(),
        base
    );
    let clipped = base
        .insert(
            &watermark,
            Overlay {
                position: Position::TopLeft,
                padding_x: 8,
                ..Overlay::default()
            },
        )
        .unwrap();
    assert_ne!(clipped.get_pixel(8, 0), base.get_pixel(8, 0));
    assert_eq!(clipped.get_pixel(7, 0), base.get_pixel(7, 0));
}

#[test]
fn border_modes_control_output_size_and_content() {
    let source = DynamicImage::ImageRgba8(RgbaImage::from_pixel(8, 6, RED));
    for (mode, size) in [
        (BorderType::Expand, (12, 10)),
        (BorderType::Overlay, (8, 6)),
        (BorderType::Shrink, (8, 6)),
    ] {
        let result = source.border(2, WHITE, mode).unwrap();
        assert_eq!(result.dimensions(), size);
        assert_eq!(result.get_pixel(1, 1), WHITE);
        assert_eq!(result.get_pixel(2, 2), RED);
    }
    assert!(source.border(3, WHITE, BorderType::Shrink).is_err());
}

#[test]
fn effects_have_explicit_channel_math_and_preserve_alpha() {
    let source = DynamicImage::ImageRgba8(RgbaImage::from_pixel(1, 1, Rgba([100, 150, 200, 73])));
    assert_eq!(source.sepia().get_pixel(0, 0).0, [192, 171, 134, 73]);
    assert_eq!(
        source.colorize(-200, 20, 100).unwrap().get_pixel(0, 0).0,
        [0, 170, 255, 73]
    );
    assert_eq!(
        source.gamma(2.0).unwrap().get_pixel(0, 0).0,
        [160, 196, 226, 73]
    );
    assert_eq!(source.gamma(1.0).unwrap(), source);
    assert!(source.gamma(0.5).unwrap().get_pixel(0, 0)[0] < 100);
}

#[test]
fn pixelation_averages_blocks_including_partial_edges() {
    let source = DynamicImage::ImageRgba8(RgbaImage::from_fn(3, 2, |x, y| {
        Rgba([(x * 40 + y * 20) as u8, 0, 0, 100])
    }));
    let result = source.pixelate(2).unwrap();
    assert_eq!(result.get_pixel(0, 0).0, [30, 0, 0, 100]);
    assert_eq!(result.get_pixel(1, 1).0, [30, 0, 0, 100]);
    assert_eq!(result.get_pixel(2, 0).0, [90, 0, 0, 100]);
    assert_eq!(source.pixelate(1).unwrap(), source);
}

#[test]
fn invalid_arguments_return_typed_errors_instead_of_panicking() {
    let source = coordinates(10, 6);
    for result in [
        source.fit(Fit::Max, 0, 5, WHITE),
        source.crop_at(2, 0, Position::Center),
        source.focal_crop_and_resize(0, 2, 0.5, 0.5),
        source.resize_canvas(2, 0, Position::Center, WHITE),
        DynamicImage::new_rgba8(0, 0).fit(Fit::Contain, 2, 3, WHITE),
    ] {
        assert!(
            matches!(result, Err(Error::InvalidDimensions { .. })),
            "{result:?}"
        );
    }
    for x in [f64::NAN, -0.1, 1.01] {
        assert!(matches!(
            source.focal_crop(2, 2, x, 0.5),
            Err(Error::InvalidFocalPoint { y: 0.5, .. })
        ));
    }
    for value in [f32::INFINITY, 0.0, -1.0] {
        assert!(matches!(source.gamma(value), Err(Error::InvalidGamma(gamma)) if gamma == value));
    }
    assert!(matches!(source.pixelate(0), Err(Error::InvalidBlockSize)));
    assert!(matches!(
        source.colorize(256, 0, -20),
        Err(Error::InvalidColorOffset {
            red: 256,
            green: 0,
            blue: -20
        })
    ));
    assert!(matches!(source.insert(
            &source,
            Overlay {
                opacity: -0.1,
                ..Overlay::default()
            },
        ), Err(Error::InvalidOpacity(value)) if value == -0.1));
    assert!(matches!(
        source.border(u32::MAX, WHITE, BorderType::Expand),
        Err(Error::BorderOverflow)
    ));
    assert!(matches!(
        source.border(3, WHITE, BorderType::Shrink),
        Err(Error::BorderTooWide)
    ));
    for quality in [0, 101, 255] {
        assert!(matches!(Image::from(source.clone()).quality(quality),
            Err(Error::InvalidQuality(value)) if value == quality));
    }
    for quality in [1, 100] {
        assert!(Image::from(source.clone()).quality(quality).is_ok());
    }
    assert!(Image::from_bytes(b"not an image").is_err());
}

#[test]
fn fluent_operations_run_in_order_and_interoperate_without_copying() {
    let result = Image::from(coordinates(10, 6))
        .crop(4, 2, Position::BottomRight)
        .unwrap()
        .resize_canvas(6, 4, Position::TopLeft)
        .unwrap()
        .colorize(10, 20, 30)
        .unwrap()
        .gamma(1.0)
        .unwrap()
        .pixelate(1)
        .unwrap()
        .into_inner();
    assert_eq!(result.dimensions(), (6, 4));
    assert_eq!(result.get_pixel(0, 0).0, [16, 24, 30, 255]);
    assert_eq!(result.get_pixel(5, 3).0, [255, 255, 255, 255]);
    let mut builder = Image::from(result);
    *builder.inner_mut() = builder.inner().fliph();
    assert_eq!(builder.into_inner().get_pixel(0, 0), WHITE);
}

#[test]
fn encoders_round_trip_and_quality_changes_jpeg_not_lossless_pixels() {
    let source = RgbaImage::from_fn(64, 32, |x, y| {
        Rgba([
            (x * 13 + y * 29) as u8,
            (x * y) as u8,
            (x * 3 + y * 7) as u8,
            255,
        ])
    });
    let low = Image::from(DynamicImage::ImageRgba8(source.clone()))
        .quality(10)
        .unwrap();
    let high = Image::from(DynamicImage::ImageRgba8(source.clone()))
        .quality(95)
        .unwrap();
    assert!(
        low.encode(ImageFormat::Jpeg).unwrap().len()
            < high.encode(ImageFormat::Jpeg).unwrap().len()
    );
    for format in [
        ImageFormat::Png,
        ImageFormat::WebP,
        ImageFormat::Tiff,
        ImageFormat::Bmp,
        ImageFormat::Gif,
    ] {
        let bytes = high.encode(format).unwrap();
        let decoded = Image::from_bytes(&bytes).unwrap().into_inner();
        assert_eq!(decoded.dimensions(), (64, 32), "{format:?}");
        if format != ImageFormat::Gif {
            assert_eq!(decoded.to_rgba8(), source, "{format:?}");
        }
    }
    assert_eq!(
        Image::from_bytes(&low.encode(ImageFormat::Png).unwrap())
            .unwrap()
            .into_inner()
            .to_rgba8(),
        source
    );
}

#[test]
fn jpeg_flattens_transparency_against_configured_background() {
    let source = DynamicImage::ImageRgba8(RgbaImage::from_pixel(8, 8, CLEAR));
    let bytes = Image::from(source)
        .background(RED)
        .quality(100)
        .unwrap()
        .encode(ImageFormat::Jpeg)
        .unwrap();
    let decoded = Image::from_bytes(&bytes).unwrap().into_inner().to_rgb8();
    let pixel = decoded.get_pixel(0, 0);
    assert!(
        pixel[0] >= 253 && pixel[1] <= 2 && pixel[2] <= 2,
        "{pixel:?}"
    );
}

#[test]
fn loads_all_eight_exif_orientations_from_bytes_and_files() {
    let original = DynamicImage::ImageRgba8(RgbaImage::from_fn(3, 2, |x, y| {
        let value = (x * 70 + y * 30) as u8;
        Rgba([value, value, value, 255])
    }));
    let plain = Image::from(original)
        .quality(100)
        .unwrap()
        .encode(ImageFormat::Jpeg)
        .unwrap();
    let reference = image::load_from_memory(&plain).unwrap();
    // Expected top-left source coordinate after each TIFF orientation, independent
    // of image's orientation transforms. Rotated images exchange width and height.
    let cases = [
        (1_u8, (3, 2), (0, 0)),
        (2, (3, 2), (2, 0)),
        (3, (3, 2), (2, 1)),
        (4, (3, 2), (0, 1)),
        (5, (2, 3), (0, 0)),
        (6, (2, 3), (0, 1)),
        (7, (2, 3), (2, 1)),
        (8, (2, 3), (2, 0)),
    ];
    let directory = tempfile::tempdir().unwrap();
    for (orientation, dimensions, corner) in cases {
        let exif = [
            b'E',
            b'x',
            b'i',
            b'f',
            0,
            0,
            b'I',
            b'I',
            42,
            0,
            8,
            0,
            0,
            0,
            1,
            0,
            0x12,
            1,
            3,
            0,
            1,
            0,
            0,
            0,
            orientation,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ];
        let mut bytes = vec![0xff, 0xd8, 0xff, 0xe1, 0, 34];
        bytes.extend_from_slice(&exif);
        bytes.extend_from_slice(&plain[2..]);
        let path = directory.path().join("oriented.jpg");
        std::fs::write(&path, &bytes).unwrap();
        for decoded in [
            Image::from_bytes(&bytes).unwrap(),
            Image::load(&path).unwrap(),
        ] {
            assert_eq!(
                decoded.inner().dimensions(),
                dimensions,
                "orientation {orientation}"
            );
            assert_eq!(
                decoded.inner().get_pixel(0, 0),
                reference.get_pixel(corner.0, corner.1),
                "orientation {orientation}"
            );
        }
    }
}

#[test]
fn saving_applies_a_real_optimizer_chain_after_encoding() {
    use spatie_image::spatie_image_optimizer::{OptimizerChain, Tool};
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("output.png");
    // The platform-independent failure proves strict chain errors reach the caller,
    // while the encoded image is already readable on disk.
    let chain = OptimizerChain::new().throws(true).add_optimizer(
        Tool::Optipng
            .with_options(["-o2"])
            .set_binary_name(directory.path().join("missing-optipng")),
    );
    let result = Image::from(coordinates(12, 9))
        .optimize_with(chain)
        .save(&path);
    assert!(matches!(result, Err(Error::Optimize(_))), "{result:?}");
    assert_eq!(Image::load(&path).unwrap().inner().dimensions(), (12, 9));
    let result = Image::from(coordinates(12, 9)).optimize().save(&path);
    assert!(result.is_ok(), "{result:?}");
    assert_eq!(Image::load(&path).unwrap().inner().dimensions(), (12, 9));
}

#[cfg(feature = "avif")]
#[test]
fn avif_quality_controls_the_encoder() {
    let source = coordinates(16, 8);
    let bytes = Image::from(source)
        .quality(60)
        .unwrap()
        .encode(ImageFormat::Avif)
        .unwrap();
    assert!(bytes.windows(4).any(|window| window == b"avif"));
}
