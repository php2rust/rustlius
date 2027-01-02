//! The core component of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core

pub mod calculator;
pub mod cart;
pub mod checker;
mod constants;
pub mod context;
pub mod currency;
pub mod customer;
pub mod distributor;
pub mod event;
pub mod exception;
pub mod factory;
pub mod filesystem;
pub mod formatter;
pub mod generator;
pub mod grid;
pub mod inventory;
pub mod locale;
pub mod model;
pub mod order;
pub mod order_processing;
pub mod payment;
pub mod positioner;
pub mod promotion;
pub mod provider;
pub mod resolver;
pub mod shipping;
pub mod state_resolver;
pub mod statistics;
pub mod taxation;
pub mod token_assigner;
pub mod translation;
pub mod updater;
pub mod uploader;

use std::sync::Once;

/// Registers the classes of the package, and those that it needs.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        ::addressing::declare();
        ::channel::declare();
        ::customer::declare();
        ::order::declare();
        ::payment::declare();
        ::product::declare();
        ::promotion::declare();
        ::resource::declare();
        ::review::declare();
        ::shipping::declare();
        ::taxation::declare();
        ::taxonomy::declare();
        ::user::declare();
        constants::declare();
        model::declare();
        checker::declare();
        provider::declare();
        translation::declare();
        filesystem::declare();
        generator::declare();
        uploader::declare();
        calculator::declare();
        cart::declare();
        context::declare();
        currency::declare();
        customer::declare();
        distributor::declare();
        event::declare();
        exception::declare();
        factory::declare();
        formatter::declare();
        grid::declare();
        inventory::declare();
        locale::declare();
        order::declare();
        order_processing::declare();
        payment::declare();
        positioner::declare();
        promotion::declare();
        resolver::declare();
        shipping::declare();
        state_resolver::declare();
        statistics::declare();
        taxation::declare();
        token_assigner::declare();
        updater::declare();
    });
}
