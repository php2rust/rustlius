//! `RequestLocaleSetter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Listener/RequestLocaleSetter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\LocaleBundle\Listener\RequestLocaleSetter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Component\Locale\Provider\LocaleProviderInterface",
            r"Symfony\Component\HttpKernel\Event\RequestEvent",
        ])
        .property("private LocaleContextInterface $localeContext")
        .property("private LocaleProviderInterface $localeProvider")
        .method(
            "__construct(\
                 LocaleContextInterface $localeContext, LocaleProviderInterface \
                 $localeProvider)",
            constructor,
        )
        .method(
            "onKernelRequest(RequestEvent $event): void",
            on_kernel_request,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeContext", args[0].clone())?;
    this.set("localeProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `onKernelRequest()`.
fn on_kernel_request(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let request = event.call("getRequest", &[])?;
    request.call(
        "setLocale",
        &[&this.get("localeContext")?.call("getLocaleCode", &[])?],
    )?;
    request.call(
        "setDefaultLocale",
        &[&this
            .get("localeProvider")?
            .call("getDefaultLocaleCode", &[])?],
    )?;
    Ok(Value::Null)
}
