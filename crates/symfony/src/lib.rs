//! The classes of Symfony that the PHP-style code of the shop makes with
//! `new`, extends or catches, and that a port has only as a Rust type.
//!
//! Upstream: none

mod asset;
mod cache;
mod date_period;
mod email_validator;
mod event;
mod exceptions;
mod form;
mod generic_event;
mod http_exceptions;
mod number_formatter;
mod security;
pub mod serializer;
pub mod session;
pub mod slug;
mod twig;
mod twig_error;
mod validator;
mod voter;

use std::sync::{Arc, Once};

use php_class::service::register_constructor;
use php_class::{Outcome, register_static_method};
use php2rs_compatibility_tools::value::{Handle, Value, ops};
use symfony_finder::Finder;
use symfony_finder::object::FinderObject;
use symfony_http_foundation::cookie_object::{self, CookieObject};
use symfony_http_foundation::request::Request;
use symfony_http_foundation::request_object::RequestObject;
use symfony_http_foundation::response_object::ResponseObject;
use symfony_http_foundation::{json_response, redirect_response, response};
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
        asset::declare();
        cache::declare();
        date_period::declare();
        email_validator::declare();
        event::declare();
        generic_event::declare();
        exceptions::declare();
        form::declare();
        http_exceptions::declare();
        number_formatter::declare();
        security::declare();
        session::declare();
        slug::declare();
        twig::declare();
        twig_error::declare();
        validator::declare();
        voter::declare();
        register_constructor(r"Symfony\Component\HttpFoundation\ParameterBag", |_| {
            Ok(parameter_bag())
        });
        register_constructor(response::CLASS, |arguments| {
            new_response(response::CLASS, arguments)
        });
        register_constructor(redirect_response::CLASS, |arguments| {
            new_response(redirect_response::CLASS, arguments)
        });
        register_constructor(json_response::CLASS, |arguments| {
            new_response(json_response::CLASS, arguments)
        });
        register_constructor(cookie_object::CLASS, CookieObject::construct);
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

/// `new $class(...$arguments)` of a class of responses.
fn new_response(class: &str, arguments: &[Value]) -> Outcome {
    ResponseObject::construct(class, arguments).unwrap_or(Ok(Value::Null))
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
