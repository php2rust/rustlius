//! `CurrencySwitchController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Controller/CurrencySwitchController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Controller\CurrencySwitchController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(crate::controller::redirect::redirect)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Currency\CurrencyStorageInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private CurrencyStorageInterface $currencyStorage")
        .property("private ChannelContextInterface $channelContext")
        .property("private ?RouterInterface $router")
        .method(
            "__construct(\
                 CurrencyStorageInterface $currencyStorage, ChannelContextInterface \
                 $channelContext, ?RouterInterface $router = null)",
            constructor,
        )
        .method(
            "switchAction(Request $request, string $code): Response",
            switch_action,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("currencyStorage", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("router", args[2].clone())?;
    Ok(Value::Null)
}

/// `switchAction()`.
fn switch_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let code = &args[1];
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    this.get("currencyStorage")?
        .call("set", &[&channel, code])?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.call("getRedirectUrl", &[request, &this.get("router")?])?],
    )
}
