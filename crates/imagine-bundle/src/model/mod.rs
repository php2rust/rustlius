//! `Model`.
//!
//! Upstream: liip/imagine-bundle Model

pub mod binary;
pub mod file_binary;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    binary::declare();
    file_binary::declare();
}
