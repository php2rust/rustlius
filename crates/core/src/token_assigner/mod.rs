//! `sylius/sylius src/Sylius/Component/Core/TokenAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/TokenAssigner

pub mod unique_id_based_order_token_assigner;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    unique_id_based_order_token_assigner::declare();
}
