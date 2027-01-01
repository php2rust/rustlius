//! `UrlBasedLocaleSwitcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Locale/UrlBasedLocaleSwitcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Locale\UrlBasedLocaleSwitcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ShopBundle\Locale\LocaleSwitcherInterface"])
        .import(&[
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .property("private UrlGeneratorInterface $urlGenerator")
        .method(
            "__construct(UrlGeneratorInterface $urlGenerator)",
            constructor,
        )
        .method(
            "handle(Request $request, string $localeCode): RedirectResponse",
            handle,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("urlGenerator", args[0].clone())?;
    Ok(Value::Null)
}

/// `handle()`.
fn handle(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[1];
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.get("urlGenerator")?.call(
            "generate",
            &[
                &Value::from("sylius_shop_homepage"),
                &Value::from(php_array!["_locale" => locale_code.clone()]),
            ],
        )?],
    )
}
