//! The models.

pub mod locale;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    locale::declare();
}
