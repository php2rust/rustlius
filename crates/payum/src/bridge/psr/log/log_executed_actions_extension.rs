//! `LogExecutedActionsExtension`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Psr/Log/LogExecutedActionsExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Psr\Log\LogExecutedActionsExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Extension\ExtensionInterface",
            r"Psr\Log\LoggerAwareInterface",
        ])
        .import(&[r"Payum\Core\Extension\Context", r"Psr\Log\LoggerInterface"])
        .property("protected $logger")
        .method("__construct(?LoggerInterface $logger = null)", constructor)
        .setter("setLogger(LoggerInterface $logger): void", "logger")
        .method("onPreExecute(Context $context)", on_pre_execute)
        .method("onExecute(Context $context)", on_execute)
        .method("onPostExecute(Context $context)", on_post_execute)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let logger = &args[0];
    this.set(
        "logger",
        match logger.clone() {
            value if value.is_truthy() => value,
            _ => construct(r"Psr\Log\NullLogger", &[])?,
        },
    )?;
    Ok(Value::Null)
}

/// `onPreExecute()`.
fn on_pre_execute(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `onExecute()`.
fn on_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    this.get("logger")?.call(
        "debug",
        &[&php::sprintf(&[
            &Value::from("[Payum] %d# %s::execute(%s)"),
            &ops::add(
                &php::count(&[&context.call("getPrevious", &[])?])?,
                &Value::from(1),
            )?,
            &call_static(
                r"Payum\Core\Debug\Humanify",
                "value",
                &[&context.call("getAction", &[])?, &Value::from(false)],
            )?,
            &call_static(
                r"Payum\Core\Debug\Humanify",
                "request",
                &[&context.call("getRequest", &[])?],
            )?,
        ])?],
    )?;
    Ok(Value::Null)
}

/// `onPostExecute()`.
fn on_post_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    if context.call("getReply", &[])?.is_truthy() {
        this.get("logger")?.call(
            "debug",
            &[&php::sprintf(&[
                &Value::from("[Payum] %d# %s::execute(%s) throws reply %s"),
                &ops::add(
                    &php::count(&[&context.call("getPrevious", &[])?])?,
                    &Value::from(1),
                )?,
                &call_static(
                    r"Payum\Core\Debug\Humanify",
                    "value",
                    &[&context.call("getAction", &[])?],
                )?,
                &call_static(
                    r"Payum\Core\Debug\Humanify",
                    "request",
                    &[&context.call("getRequest", &[])?],
                )?,
                &call_static(
                    r"Payum\Core\Debug\Humanify",
                    "request",
                    &[&context.call("getReply", &[])?],
                )?,
            ])?],
        )?;
    } else if context.call("getException", &[])?.is_truthy() {
        this.get("logger")?.call(
            "debug",
            &[&php::sprintf(&[
                &Value::from("[Payum] %d# %s::execute(%s) throws exception %s"),
                &ops::add(
                    &php::count(&[&context.call("getPrevious", &[])?])?,
                    &Value::from(1),
                )?,
                &if context.call("getAction", &[])?.is_truthy() {
                    call_static(
                        r"Payum\Core\Debug\Humanify",
                        "value",
                        &[&context.call("getAction", &[])?],
                    )?
                } else {
                    "Gateway".into()
                },
                &call_static(
                    r"Payum\Core\Debug\Humanify",
                    "request",
                    &[&context.call("getRequest", &[])?],
                )?,
                &call_static(
                    r"Payum\Core\Debug\Humanify",
                    "value",
                    &[&context.call("getException", &[])?],
                )?,
            ])?],
        )?;
    }
    Ok(Value::Null)
}
