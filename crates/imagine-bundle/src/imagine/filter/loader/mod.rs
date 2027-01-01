//! `liip/imagine-bundle/Imagine/Filter/Loader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader

pub mod auto_rotate_filter_loader;
pub mod background_filter_loader;
pub mod crop_filter_loader;
pub mod downscale_filter_loader;
pub mod fixed_filter_loader;
pub mod flip_filter_loader;
pub mod grayscale_filter_loader;
pub mod interlace_filter_loader;
pub mod paste_filter_loader;
pub mod relative_resize_filter_loader;
pub mod resample_filter_loader;
pub mod resize_filter_loader;
pub mod rotate_filter_loader;
pub mod scale_filter_loader;
pub mod strip_filter_loader;
pub mod thumbnail_filter_loader;
pub mod upscale_filter_loader;
pub mod watermark_filter_loader;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    auto_rotate_filter_loader::declare();
    background_filter_loader::declare();
    crop_filter_loader::declare();
    scale_filter_loader::declare();
    downscale_filter_loader::declare();
    fixed_filter_loader::declare();
    flip_filter_loader::declare();
    grayscale_filter_loader::declare();
    interlace_filter_loader::declare();
    paste_filter_loader::declare();
    relative_resize_filter_loader::declare();
    resample_filter_loader::declare();
    resize_filter_loader::declare();
    rotate_filter_loader::declare();
    strip_filter_loader::declare();
    thumbnail_filter_loader::declare();
    upscale_filter_loader::declare();
    watermark_filter_loader::declare();
}
