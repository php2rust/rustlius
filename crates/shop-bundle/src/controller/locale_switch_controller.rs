//! `LocaleSwitchController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Controller/LocaleSwitchController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Controller\LocaleSwitchController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ShopBundle\Locale\LocaleSwitcherInterface",
            r"Sylius\Component\Locale\Provider\LocaleProviderInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("private LocaleProviderInterface $localeProvider")
        .property("private LocaleSwitcherInterface $localeSwitcher")
        .method(
            "__construct(\
                 LocaleProviderInterface $localeProvider, LocaleSwitcherInterface \
                 $localeSwitcher)",
            constructor,
        )
        .method(
            "switchAction(Request $request, ?string $code = null): Response",
            switch_action,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeProvider", args[0].clone())?;
    this.set("localeSwitcher", args[1].clone())?;
    Ok(Value::Null)
}

/// `switchAction()`.
fn switch_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut code = args[1].clone();
    if code.is_null() {
        code = this
            .get("localeProvider")?
            .call("getDefaultLocaleCode", &[])?;
    }
    if !php::in_array(&[
        &code,
        &this
            .get("localeProvider")?
            .call("getAvailableLocalesCodes", &[])?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[
                &Value::from(406),
                &php::sprintf(&[&Value::from("The locale code \"%s\" is invalid."), &code])?,
            ],
        )?);
    }
    this.get("localeSwitcher")?
        .call("handle", &[request, &code])
}
