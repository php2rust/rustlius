//! `EventDispatcherExtension`.
//!
//! Upstream: payum/payum-bundle/Extension/EventDispatcherExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Extension\EventDispatcherExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Extension\ExtensionInterface"])
        .import(&[
            r"Payum\Core\Extension\Context",
            r"Symfony\Contracts\EventDispatcher\EventDispatcherInterface",
        ])
        .property("private EventDispatcherInterface $dispatcher")
        .setter(
            "__construct(EventDispatcherInterface $dispatcher)",
            "dispatcher",
        )
        .method("onPreExecute(Context $context): void", on_pre_execute)
        .method("onExecute(Context $context): void", on_execute)
        .method("onPostExecute(Context $context): void", on_post_execute)
        .register();
}

/// `onPreExecute()`.
fn on_pre_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let event = construct(r"Payum\Bundle\PayumBundle\Event\ExecuteEvent", &[context])?;
    this.get("dispatcher")?.call(
        "dispatch",
        &[&event, &Value::from("payum.gateway.pre_execute")],
    )?;
    Ok(Value::Null)
}

/// `onExecute()`.
fn on_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let event = construct(r"Payum\Bundle\PayumBundle\Event\ExecuteEvent", &[context])?;
    this.get("dispatcher")?
        .call("dispatch", &[&event, &Value::from("payum.gateway.execute")])?;
    Ok(Value::Null)
}

/// `onPostExecute()`.
fn on_post_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let event = construct(r"Payum\Bundle\PayumBundle\Event\ExecuteEvent", &[context])?;
    this.get("dispatcher")?.call(
        "dispatch",
        &[&event, &Value::from("payum.gateway.post_execute")],
    )?;
    Ok(Value::Null)
}
