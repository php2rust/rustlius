//! `RequestNotSupportedException`.
//!
//! Upstream: payum/core/Payum/Core/Exception/RequestNotSupportedException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Exception\RequestNotSupportedException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Exception\InvalidArgumentException")
        .import(&[r"Payum\Core\Action\ActionInterface"])
        .property("protected $request")
        .property("protected $action")
        .getter("getRequest()", "request")
        .getter("getAction()", "action")
        .method(
            "static assertSupports(ActionInterface $action, $request)",
            assert_supports,
        )
        .method("static create($request)", create)
        .method(
            "static createActionNotSupported(ActionInterface $action, $request)",
            create_action_not_supported,
        )
        .method("protected static suggestions($request)", suggestions)
        .register();
}

/// `assertSupports()`.
fn assert_supports(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    let request = &args[1];
    if loose(&Value::from(false), &action.call("supports", &[request])?) {
        return Err(php::to_thrown(
            &this.call("createActionNotSupported", &[action, request])?,
        ));
    }
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let exception = construct(
        r"Payum\Core\Exception\RequestNotSupportedException",
        &[&php::sprintf(&[
            &Value::from("Request %s is not supported. %s"),
            &call_static(r"Payum\Core\Debug\Humanify", "request", &[request])?,
            &php::implode(&[&Value::from(" "), &this.call("suggestions", &[request])?])?,
        ])?],
    )?;
    exception.set("request", request.clone())?;
    Ok(exception)
}

/// `createActionNotSupported()`.
fn create_action_not_supported(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    let request = &args[1];
    let exception = construct(
        r"Payum\Core\Exception\RequestNotSupportedException",
        &[&php::sprintf(&[
            &Value::from("Action %s is not supported the request %s. %s"),
            &call_static(r"Payum\Core\Debug\Humanify", "value", &[action])?,
            &call_static(r"Payum\Core\Debug\Humanify", "request", &[request])?,
            &php::implode(&[&Value::from(" "), &this.call("suggestions", &[request])?])?,
        ])?],
    )?;
    exception.set("request", request.clone())?;
    exception.set("action", action.clone())?;
    Ok(exception)
}

/// `suggestions()`.
fn suggestions(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut suggestions = Value::from(PhpArray::new());
    if request.is_a(r"Payum\Core\Request\Generic")
        && request
            .call("getModel", &[])?
            .is_a(r"Payum\Core\Storage\IdentityInterface")
    {
        php::assign(
            &mut suggestions,
            &[None],
            php::sprintf(&[
                &Value::from(
                    "Make sure the storage extension for \"%s\" is registered to the gateway.",
                ),
                &request.call("getModel", &[])?.call("getClass", &[])?,
            ])?,
        )?;
        php::assign(
            &mut suggestions,
            &[None],
            php::sprintf(&[
                &Value::from("Make sure the storage find method returns an instance by id \"%s\"."),
                &request.call("getModel", &[])?.call("getId", &[])?,
            ])?,
        )?;
    }
    php::assign(
        &mut suggestions,
        &[None],
        "Make sure the gateway supports the requests and there is an action which \
                 supports this request (The method returns true)."
            .into(),
    )?;
    php::assign(
        &mut suggestions,
        &[None],
        "There may be a bug, so look for a related issue on the issue tracker.".into(),
    )?;
    Ok(suggestions)
}
