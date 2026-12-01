# Changelog

All notable changes to `spatie-image` will be documented in this file.

## 1.0.1 - 2026-12-01

- Replace `Error::InvalidArgument` messages with typed validation variants and rejected values.
- Add validation boundary coverage and a runnable error-handling guide.
- Enforce selected ownership, collection and consuming-builder Clippy lints.
- Use `spatie-image-optimizer` 1.0.3 for configured save hooks and its public re-export.

### Upgrading from 1.0.0

Match the typed validation variants, such as `InvalidQuality(value)` or `InvalidDimensions { width, height }`, instead of `Error::InvalidArgument`. Display messages are not a stable parsing interface.

Custom optimization chains must use `spatie-image-optimizer` 1.0.3 or newer. Its `OptimizerStatus::Failed` retains an error instead of a string, and `get_optimizers()` returns an iterator instead of a slice. The optimizer trait and save-hook workflow are unchanged.

## 1.0.0 - 2026-11-30

- Initial release with fit modes, anchored and focal crops, automatic EXIF orientation, compositing, borders, canvas resizing and color effects.
- Fluent builder and extension methods on `image::DynamicImage`.
- Unified encoder quality and a file optimization hook using `spatie-image-optimizer`.
