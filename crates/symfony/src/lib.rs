//! The classes of Symfony that the PHP-style code of the shop makes with
//! `new`, extends or catches, and that a port has only as a Rust type.
//!
//! Upstream: none

mod event;
mod exceptions;
mod generic_event;
mod validator;

use std::sync::Once;

use php_class::register_static_method;
use php_class::service::register_constructor;
use php2rs_compatibility_tools::value::{Handle, Value};
use symfony_finder::Finder;
use symfony_finder::object::FinderObject;
use symfony_http_foundation::request::Request;
use symfony_http_foundation::request_object::RequestObject;

/// Registers the classes.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        event::declare();
        generic_event::declare();
        exceptions::declare();
        validator::declare();
        register_constructor(
            r"Symfony\Component\HttpFoundation\ParameterBag",
            parameter_bag,
        );
        register_constructor(FinderObject::CLASS, finder);
        register_static_method(FinderObject::CLASS, "create", |_| Ok(finder()));
    });
}

/// `new ParameterBag()`: the attributes of a request that nobody else has.
fn parameter_bag() -> Value {
    let request = RequestObject::value(Handle::new(Request::default()));
    request
        .as_object()
        .and_then(|request| request.property(b"attributes"))
        .unwrap_or_default()
}

/// `new Finder()`.
fn finder() -> Value {
    Value::new_object(FinderObject::from(Finder::new()))
}
