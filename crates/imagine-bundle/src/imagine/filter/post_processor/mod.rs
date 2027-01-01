//! `liip/imagine-bundle/Imagine/Filter/PostProcessor`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/PostProcessor

pub mod abstract_post_processor;
pub mod cwebp_post_processor;
pub mod jpeg_optim_post_processor;
pub mod moz_jpeg_post_processor;
pub mod opti_png_post_processor;
pub mod pngquant_post_processor;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    abstract_post_processor::declare();
    cwebp_post_processor::declare();
    jpeg_optim_post_processor::declare();
    moz_jpeg_post_processor::declare();
    opti_png_post_processor::declare();
    pngquant_post_processor::declare();
}
