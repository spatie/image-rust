# Changelog

All notable changes to `spatie-image` will be documented in this file.

## Unreleased

- Replace `Error::InvalidArgument` messages with typed validation variants and rejected values.
- Add validation boundary coverage and a runnable error-handling guide.
- Enforce selected ownership, collection and consuming-builder Clippy lints.

## 1.0.0 - 2026-11-30

- Initial release with fit modes, anchored and focal crops, automatic EXIF orientation, compositing, borders, canvas resizing and color effects.
- Fluent builder and extension methods on `image::DynamicImage`.
- Unified encoder quality and a file optimization hook using `spatie-image-optimizer`.
