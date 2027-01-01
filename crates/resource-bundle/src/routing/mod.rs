//! The routes of the resources: a route file with the type
//! `sylius.resource` names a resource, and the loader makes its pages.
//!
//! Upstream: none

mod configuration;
mod resource_loader;

pub use resource_loader::ResourceLoader;
pub(crate) use resource_loader::register_classes;
