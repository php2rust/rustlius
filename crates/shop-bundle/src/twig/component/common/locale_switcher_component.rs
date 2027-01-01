//! `LocaleSwitcherComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Common/LocaleSwitcherComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Common\LocaleSwitcherComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Component\Locale\Provider\LocaleProviderInterface",
        ])
        .property("protected LocaleContextInterface $localeContext")
        .property("protected LocaleProviderInterface $localeProvider")
        .method(
            "__construct(\
                 LocaleContextInterface $localeContext, LocaleProviderInterface \
                 $localeProvider)",
            constructor,
        )
        .method("activeLocale(): string", active_locale)
        .method("availableLocales(): array", available_locales)
        .attribute("", "AsTwigComponent", &[])
        .attribute(
            "activeLocale",
            "ExposeInTemplate",
            &[("0", "active_locale".into())],
        )
        .attribute(
            "availableLocales",
            "ExposeInTemplate",
            &[("0", "available_locales".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeContext", args[0].clone())?;
    this.set("localeProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `activeLocale()`.
fn active_locale(this: &Value, _: &[Value]) -> Outcome {
    this.get("localeContext")?.call("getLocaleCode", &[])
}

/// `availableLocales()`.
fn available_locales(this: &Value, _: &[Value]) -> Outcome {
    this.get("localeProvider")?
        .call("getAvailableLocalesCodes", &[])
}
