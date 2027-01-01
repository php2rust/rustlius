//! `AbstractExtension`, which the Twig extensions of the shop extend, and
//! the callables that they make.
//!
//! Upstream: twig/twig Extension/AbstractExtension.php

use php_class::prelude::*;
use php_class::service::register_constructor;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_twig_bridge::service::{CallableKind, CallableObject};

/// Registers the classes.
pub fn declare() {
    let none = || Ok(PhpArray::new().into());
    Class::new(r"Twig\Extension\AbstractExtension")
        .implements(&[
            r"Twig\Extension\LastModifiedExtensionInterface",
            r"Twig\Extension\ExtensionInterface",
        ])
        .method("getTokenParsers()", move |_, _| none())
        .method("getNodeVisitors()", move |_, _| none())
        .method("getFilters()", move |_, _| none())
        .method("getTests()", move |_, _| none())
        .method("getFunctions()", move |_, _| none())
        .method("getOperators()", move |_, _| none())
        .method("getExpressionParsers(): array", move |_, _| none())
        .register();
    register_constructor(CallableKind::Function.class(), |arguments| {
        CallableObject::construct(CallableKind::Function, arguments)
    });
    register_constructor(CallableKind::Filter.class(), |arguments| {
        CallableObject::construct(CallableKind::Filter, arguments)
    });
    register_constructor(CallableKind::Test.class(), |arguments| {
        CallableObject::construct(CallableKind::Test, arguments)
    });
}
