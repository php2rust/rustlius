//! `liip/imagine-bundle/Binary`.
//!
//! Upstream: liip/imagine-bundle/Binary

pub mod simple_mime_type_guesser;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    simple_mime_type_guesser::declare();
}
