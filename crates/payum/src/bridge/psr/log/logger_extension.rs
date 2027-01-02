//! `LoggerExtension`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Psr/Log/LoggerExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Psr\Log\LoggerExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Extension\ExtensionInterface",
            r"Psr\Log\LoggerAwareInterface",
        ])
        .import(&[r"Payum\Core\Extension\Context", r"Psr\Log\LoggerInterface"])
        .property("protected $logger")
        .property("protected $nullLogger")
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
    this.set("nullLogger", construct(r"Psr\Log\NullLogger", &[])?)?;
    this.set(
        "logger",
        match logger.clone() {
            value if value.is_truthy() => value,
            _ => this.get("nullLogger")?,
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
    let action = context.call("getAction", &[])?;
    if action.is_a(r"Psr\Log\LoggerAwareInterface") {
        action.call("setLogger", &[&this.get("logger")?])?;
    }
    Ok(Value::Null)
}

/// `onPostExecute()`.
fn on_post_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let action = context.call("getAction", &[])?;
    if action.is_a(r"Psr\Log\LoggerAwareInterface") {
        action.call("setLogger", &[&this.get("nullLogger")?])?;
    }
    Ok(Value::Null)
}
