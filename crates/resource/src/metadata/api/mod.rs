//! `sylius/resource/Metadata/Api`.
//!
//! Upstream: sylius/resource/Metadata/Api

pub mod delete;
pub mod get;
pub mod get_collection;
pub mod patch;
pub mod post;
pub mod put;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    delete::declare();
    get::declare();
    get_collection::declare();
    patch::declare();
    post::declare();
    put::declare();
}
