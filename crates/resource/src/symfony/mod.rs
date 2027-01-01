//! `sylius/resource/Symfony`.
//!
//! Upstream: sylius/resource/Symfony

pub mod controller;
pub mod event_dispatcher;
pub mod event_listener;
pub mod expression_language;
pub mod form;
pub mod request;
pub mod response;
pub mod routing;
pub mod security;
pub mod serializer;
pub mod session;
pub mod validator;
pub mod workflow;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    controller::declare();
    event_dispatcher::declare();
    event_listener::declare();
    expression_language::declare();
    form::declare();
    request::declare();
    response::declare();
    routing::declare();
    security::declare();
    serializer::declare();
    session::declare();
    validator::declare();
    workflow::declare();
}
