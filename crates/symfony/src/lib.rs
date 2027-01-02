//! The classes of Symfony that the PHP-style code of the shop makes with
//! `new`, extends or catches, and that a port has only as a Rust type.
//!
//! Upstream: none

mod asset;
mod cache;
pub mod controller;
mod date_period;
mod email_validator;
mod event;
mod exceptions;
mod expression_language;
mod form;
mod generic_event;
mod http_exceptions;
mod number_formatter;
mod parameter_bag;
mod security;
mod security_handlers;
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
use php2rs_compatibility_tools::value::{PhpArray, Value, ops};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::to_thrown;
use symfony_error_handler::FlattenException;
use symfony_finder::Finder;
use symfony_finder::object::FinderObject;
use symfony_http_foundation::cookie_object::{self, CookieObject};
use symfony_http_foundation::request::Request;
use symfony_http_foundation::response_object::ResponseObject;
use symfony_http_foundation::{
    binary_file_response, json_response, redirect_response, response, streamed_response,
};
use symfony_http_kernel::flatten_exception_object::FlattenExceptionObject;
use symfony_messenger::stamp::{DelayStamp, DispatchAfterCurrentBusStamp};
use symfony_mime::address;
use symfony_mime::objects::{AddressObject, EMAIL, EmailObject};
use symfony_property_access::dependency_injection::PropertyAccessorObject;
use symfony_property_access::{PropertyAccess, PropertyPath};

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
        expression_language::declare();
        form::declare();
        http_exceptions::declare();
        number_formatter::declare();
        parameter_bag::declare();
        security::declare();
        security_handlers::declare();
        session::declare();
        slug::declare();
        twig::declare();
        twig_error::declare();
        validator::declare();
        voter::declare();
        register_constructor(response::CLASS, |arguments| {
            new_response(response::CLASS, arguments)
        });
        register_constructor(redirect_response::CLASS, |arguments| {
            new_response(redirect_response::CLASS, arguments)
        });
        register_constructor(streamed_response::CLASS, |arguments| {
            new_response(streamed_response::CLASS, arguments)
        });
        register_constructor(binary_file_response::CLASS, |arguments| {
            new_response(binary_file_response::CLASS, arguments)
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
        register_constructor(PropertyPath::CLASS, |arguments| {
            let path = arguments
                .first()
                .and_then(Value::to_php_string)
                .unwrap_or_default();
            PropertyPath::new(&path.to_string_lossy())
                .map(PropertyPath::object)
                .map_err(|error| error.to_thrown())
        });
        register_static_method(address::CLASS, "create", |arguments| {
            let arguments: Vec<Value> = arguments.iter().copied().cloned().collect();
            AddressObject::create(&arguments)
        });
        register_static_method(
            FlattenException::CLASS,
            "createFromThrowable",
            |arguments| {
                let arguments: Vec<Value> = arguments.iter().copied().cloned().collect();
                FlattenExceptionObject::create_from_throwable(&arguments)
            },
        );
        register_static_method(PROPERTY_ACCESS, "createPropertyAccessor", |_| {
            let accessor = Arc::new(PropertyAccess::create_property_accessor());
            Ok(Value::new_object(PropertyAccessorObject(accessor)))
        });
        php_class::intl::declare();
        register_static_method(
            r"Symfony\Component\HttpFoundation\Request",
            "getTrustedHosts",
            |_| {
                let hosts = Request::get_trusted_hosts().into_iter();
                Ok(PhpArray::list(hosts.map(Value::from)).into())
            },
        );
        register_static_method(FinderObject::CLASS, "create", |_| Ok(finder()));
        controller::declare();
    });
}

/// `new $class(...$arguments)` of a class of responses.
fn new_response(class: &str, arguments: &[Value]) -> Outcome {
    ResponseObject::construct(class, arguments).unwrap_or(Ok(Value::Null))
}

/// `new Finder()`.
fn finder() -> Value {
    Value::new_object(FinderObject::from(Finder::new()))
}

/// `new $class(...$arguments)` of a class in the registry of the port.
fn port_object(registry: &ClassRegistry, class: &str, arguments: &[Value]) -> Outcome {
    let constructor = registry
        .class(class)
        .and_then(|class| class.constructor.clone());
    let arguments = PhpArray::list(arguments.iter().cloned());
    constructor.map_or(Ok(Value::Null), |constructor| {
        constructor.call(&arguments).map_err(to_thrown)
    })
}
