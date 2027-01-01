//! `StorageBasedLocaleSwitcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Locale/StorageBasedLocaleSwitcher.php

use php_class::prelude::*;

use crate::controller::redirect_trait::redirect;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Locale\StorageBasedLocaleSwitcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ShopBundle\Locale\LocaleSwitcherInterface"])
        .uses(redirect)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Locale\LocaleStorageInterface",
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private LocaleStorageInterface $localeStorage")
        .property("private ChannelContextInterface $channelContext")
        .property("private ?RouterInterface $router")
        .method(
            "__construct(\
                 LocaleStorageInterface $localeStorage, ChannelContextInterface \
                 $channelContext, ?RouterInterface $router = null)",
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
    this.set("localeStorage", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("router", args[2].clone())?;
    if this.get("router")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/shop-bundle"),
            &Value::from("2.1"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(r"Symfony\Component\Routing\RouterInterface"),
            &Value::from(r"Sylius\Bundle\ShopBundle\Locale\StorageBasedLocaleSwitcher"),
        ])?;
    }
    Ok(Value::Null)
}

/// `handle()`.
fn handle(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let locale_code = &args[1];
    this.get("localeStorage")?.call(
        "set",
        &[
            &this.get("channelContext")?.call("getChannel", &[])?,
            locale_code,
        ],
    )?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.call(
            "getRedirectUrl",
            &[
                request,
                &this.get("router")?,
                &Value::from("sylius_shop_homepage"),
                &Value::from(php_array!["_locale" => locale_code.clone()]),
            ],
        )?],
    )
}
