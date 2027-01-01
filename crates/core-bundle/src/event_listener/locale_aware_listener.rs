//! `LocaleAwareListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/LocaleAwareListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\LocaleAwareListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
.import(&[r"Symfony\Component\HttpKernel\Event\FinishRequestEvent", r"Symfony\Component\HttpKernel\Event\RequestEvent"])
.property(r"private \Symfony\Component\HttpKernel\EventListener\LocaleAwareListener $decoratedListener")
.method("__construct(\
                 \\Symfony\\Component\\HttpKernel\\EventListener\\LocaleAwareListener \
                 $decoratedListener)", constructor)
.method("onKernelRequest(RequestEvent $event): void", on_kernel_request)
.method("onKernelFinishRequest(FinishRequestEvent $event): void", on_kernel_finish_request)
.method("static getSubscribedEvents(): array", get_subscribed_events)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedListener", args[0].clone())?;
    Ok(Value::Null)
}

/// `onKernelRequest()`.
fn on_kernel_request(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.get("decoratedListener")?
        .call("onKernelRequest", &[event])?;
    Ok(Value::Null)
}

/// `onKernelFinishRequest()`.
fn on_kernel_finish_request(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.get("decoratedListener")?
        .call("onKernelFinishRequest", &[event])?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.request" => Value::from(php_array![Value::from(php_array!["onKernelRequest", 4])]), "kernel.finish_request" => Value::from(php_array![Value::from(php_array!["onKernelFinishRequest", -15])])],
    ))
}
