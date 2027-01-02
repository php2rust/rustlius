//! Port of payum/core: payment gateways, their actions and their storages.
//!
//! Not ported: the storages of Propel, Laminas and Zend, the Guzzle bridge, the cypher of Defuse,
//! and the Symfony bridge, which the classes of payum/payum-bundle replace.
//!
//! Upstream: payum/core

pub mod action;
pub mod api_aware;
pub mod bridge;
pub mod core_gateway_factory;
pub mod debug;
pub mod exception;
pub mod extension;
pub mod gateway;
pub mod gateway_aware;
pub mod gateway_factory;
pub mod iso4217;
pub mod model;
#[expect(
    clippy::module_inception,
    reason = "the class has the name of its package"
)]
pub mod payum;
pub mod payum_builder;
pub mod random;
pub mod registry;
pub mod reply;
pub mod request;
pub mod security;
pub mod storage;

use std::sync::Once;

static DECLARED: Once = Once::new();

/// Registers the classes of the package, each after its parent.
pub fn declare() {
    DECLARED.call_once(|| {
        php_class::array_object::declare();
        // The registry asks if a model is a proxy.
        php_class::interface(
            r"Doctrine\Persistence\Proxy",
            &["__load", "__isInitialized"],
        );
        ::iso4217::declare();
        payum_iso4217::declare();
        exception::declare();
        model::declare();
        request::declare();
        reply::declare();
        bridge::declare();
        storage::declare();
        security::declare();
        registry::declare();
        iso4217::declare();
        extension::declare();
        debug::declare();
        action::declare();
        gateway::declare();
        core_gateway_factory::declare();
        gateway_factory::declare();
        payum::declare();
        payum_builder::declare();
    });
}
