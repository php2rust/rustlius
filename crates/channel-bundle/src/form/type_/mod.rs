//! `sylius/sylius src/Sylius/Bundle/ChannelBundle/Form/Type`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ChannelBundle/Form/Type

pub mod channel_choice_type;
pub mod channel_type;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    channel_choice_type::declare();
    channel_type::declare();
}
