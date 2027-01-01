//! The models.

pub mod currency;
pub mod exchange_rate;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    currency::declare();
    exchange_rate::declare();
}
