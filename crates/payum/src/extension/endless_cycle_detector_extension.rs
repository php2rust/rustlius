//! `EndlessCycleDetectorExtension`.
//!
//! Upstream: payum/core/Payum/Core/Extension/EndlessCycleDetectorExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Extension\EndlessCycleDetectorExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Extension\ExtensionInterface"])
        .property("protected $limit")
        .setter("__construct($limit = 100)", "limit")
        .method("onPreExecute(Context $context)", on_pre_execute)
        .method("onExecute(Context $context)", on_execute)
        .method("onPostExecute(Context $context)", on_post_execute)
        .register();
}

/// `onPreExecute()`.
fn on_pre_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    if !ops::less(
        &php::count(&[&context.call("getPrevious", &[])?])?,
        &this.get("limit")?,
    ) {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&php::sprintf(&[
                &Value::from(
                    "Possible endless cycle detected. ::onPreExecute was called %d times before \
                 reach the limit.",
                ),
                &this.get("limit")?,
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `onExecute()`.
fn on_execute(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `onPostExecute()`.
fn on_post_execute(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
