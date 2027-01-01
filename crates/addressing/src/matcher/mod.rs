//! `sylius/sylius src/Sylius/Component/Addressing/Matcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Matcher

pub mod zone_matcher;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    zone_matcher::declare();
}
