//! Port of pagerfanta/pagerfanta: lists in pages.
//!
//! Lists with a cursor in place of a page number, and the adapters for
//! Elastica and Solarium, are not ported.
//!
//! Upstream: pagerfanta/pagerfanta lib/Core

pub mod adapter;
pub mod cursor;
pub mod doctrine;
pub mod exception;
mod pagerfanta;
pub mod position;
pub mod route_generator;
pub mod view;

use std::sync::Once;

/// Registers the classes of the package.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        adapter::declare();
        exception::declare();
        position::declare();
        route_generator::declare();
        view::declare();
        pagerfanta::declare();
        doctrine::declare();
        cursor::declare();
    });
}
