//! `Humanify`.
//!
//! Upstream: payum/core/Payum/Core/Debug/Humanify.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Debug\Humanify";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .method("static request($request)", request)
        .method("static value($value, $shortClass = true)", value)
        .method("private __construct()", constructor)
        .register();
}

/// `request()`.
fn request(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut return_ = this.call("value", &[request])?;
    let mut details = Value::from(PhpArray::new());
    if request.is_a(r"Payum\Core\Model\ModelAggregateInterface") {
        php::assign(
            &mut details,
            &[None],
            php::sprintf(&[
                &Value::from("model: %s"),
                &this.call("value", &[&request.call("getModel", &[])?])?,
            ])?,
        )?;
    }
    if request.is_a(r"Payum\Core\Reply\HttpRedirect") {
        php::assign(
            &mut details,
            &[None],
            php::sprintf(&[&Value::from("url: %s"), &request.call("getUrl", &[])?])?,
        )?;
    }
    if loose(&Value::from(false), &Value::from(!details.is_truthy())) {
        return_ = php::concat(&[
            &return_,
            &php::sprintf(&[
                &Value::from("{%s}"),
                &php::implode(&[&Value::from(", "), &details])?,
            ])?,
        ])?;
    }
    Ok(return_)
}

/// `value()`.
fn value(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let short_class = &args[1];
    if php::is_object(&[value])?.is_truthy() {
        if short_class.is_truthy() {
            let ro = construct("ReflectionObject", &[value])?;
            return ro.call("getShortName", &[]);
        }
        return php::get_class(&[value]);
    }
    php::gettype(&[value])
}

/// `__construct()`.
fn constructor(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
