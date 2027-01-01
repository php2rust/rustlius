//! `RegistrationThankYouController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Controller/RegistrationThankYouController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Controller\RegistrationThankYouController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
            r"Twig\Environment",
        ])
        .property("private Environment $twig")
        .property("private ChannelContextInterface $channelContext")
        .property("private RouterInterface $router")
        .method(
            "__construct(\
                 Environment $twig, ChannelContextInterface $channelContext, RouterInterface \
                 $router)",
            constructor,
        )
        .method("thankYouAction(): Response", thank_you_action)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("twig", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("router", args[2].clone())?;
    Ok(Value::Null)
}

/// `thankYouAction()`.
fn thank_you_action(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    if channel
        .call("isAccountVerificationRequired", &[])?
        .is_truthy()
    {
        return construct(
            r"Symfony\Component\HttpFoundation\Response",
            &[&this.get("twig")?.call(
                "render",
                &[&Value::from(
                    "@SyliusShop/account/register_thank_you.html.twig",
                )],
            )?],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("router")?
            .call("generate", &[&Value::from("sylius_shop_account_dashboard")])?],
    )
}
