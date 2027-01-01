//! The classes of Symfony that the PHP-style code of the shop makes with
//! `new`, extends or catches, and that a port has only as a Rust type.
//!
//! Upstream: none

mod date_period;
mod email_validator;
mod event;
mod exceptions;
mod generic_event;
mod security;
pub mod session;
pub mod slug;
mod twig;
mod validator;
mod voter;

use std::sync::{Arc, Once};

use php_class::register_static_method;
use php_class::service::register_constructor;
use php2rs_compatibility_tools::value::{Handle, Value, ops};
use symfony_finder::Finder;
use symfony_finder::object::FinderObject;
use symfony_http_foundation::request::Request;
use symfony_http_foundation::request_object::RequestObject;
use symfony_messenger::stamp::{DelayStamp, DispatchAfterCurrentBusStamp};
use symfony_mime::address;
use symfony_mime::objects::{AddressObject, EMAIL, EmailObject};
use symfony_property_access::PropertyAccess;
use symfony_property_access::dependency_injection::PropertyAccessorObject;

const PROPERTY_ACCESS: &str = r"Symfony\Component\PropertyAccess\PropertyAccess";

/// Registers the classes.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        date_period::declare();
        email_validator::declare();
        event::declare();
        generic_event::declare();
        exceptions::declare();
        security::declare();
        session::declare();
        slug::declare();
        twig::declare();
        validator::declare();
        voter::declare();
        register_constructor(r"Symfony\Component\HttpFoundation\ParameterBag", |_| {
            Ok(parameter_bag())
        });
        register_constructor(FinderObject::CLASS, |_| Ok(finder()));
        register_constructor(DispatchAfterCurrentBusStamp::CLASS, |_| {
            Ok(Value::new_object(DispatchAfterCurrentBusStamp::default()))
        });
        register_constructor(DelayStamp::CLASS, |arguments| {
            let delay = arguments.first().map_or(0, ops::to_int);
            Ok(Value::new_object(DelayStamp::new(delay)))
        });
        register_constructor(EMAIL, |_| Ok(EmailObject::construct()));
        register_constructor(address::CLASS, AddressObject::construct);
        register_static_method(address::CLASS, "create", |arguments| {
            let arguments: Vec<Value> = arguments.iter().copied().cloned().collect();
            AddressObject::create(&arguments)
        });
        register_static_method(PROPERTY_ACCESS, "createPropertyAccessor", |_| {
            let accessor = Arc::new(PropertyAccess::create_property_accessor());
            Ok(Value::new_object(PropertyAccessorObject(accessor)))
        });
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
