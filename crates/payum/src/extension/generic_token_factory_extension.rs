//! `GenericTokenFactoryExtension`.
//!
//! Upstream: payum/core/Payum/Core/Extension/GenericTokenFactoryExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Extension\GenericTokenFactoryExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Extension\ExtensionInterface"])
        .import(&[r"Payum\Core\Security\GenericTokenFactoryInterface"])
        .property("protected $genericTokenFactory")
        .setter(
            "__construct(GenericTokenFactoryInterface $genericTokenFactory)",
            "genericTokenFactory",
        )
        .method("onPreExecute(Context $context)", on_pre_execute)
        .method("onExecute(Context $context)", on_execute)
        .method("onPostExecute(Context $context)", on_post_execute)
        .register();
}

/// `onPreExecute()`.
fn on_pre_execute(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `onExecute()`.
fn on_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let action = context.call("getAction", &[])?;
    if action.is_a(r"Payum\Core\Security\GenericTokenFactoryAwareInterface") {
        action.call(
            "setGenericTokenFactory",
            &[&this.get("genericTokenFactory")?],
        )?;
    }
    Ok(Value::Null)
}

/// `onPostExecute()`.
fn on_post_execute(_: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let action = context.call("getAction", &[])?;
    if action.is_a(r"Payum\Core\Security\GenericTokenFactoryAwareInterface") {
        action.call("setGenericTokenFactory", &[&Value::Null])?;
    }
    Ok(Value::Null)
}
