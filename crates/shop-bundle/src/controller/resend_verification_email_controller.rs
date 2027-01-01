//! `ResendVerificationEmailController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Controller/ResendVerificationEmailController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Controller\ResendVerificationEmailController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Messenger\MessageBusInterface",
            r"Symfony\Component\Routing\RouterInterface",
            r"Symfony\Component\Security\Csrf\CsrfTokenManagerInterface",
            r"Symfony\Component\Security\Http\Authentication\AuthenticationUtils",
        ])
        .property("private RouterInterface $router")
        .property("private ChannelContextInterface $channelContext")
        .property("private LocaleContextInterface $localeContext")
        .property("private MessageBusInterface $commandBus")
        .property("private AuthenticationUtils $authenticationUtils")
        .property("private CsrfTokenManagerInterface $csrfTokenManager")
        .method(
            "__construct(\
                 RouterInterface $router, ChannelContextInterface $channelContext, \
                 LocaleContextInterface $localeContext, MessageBusInterface $commandBus, \
                 AuthenticationUtils $authenticationUtils, CsrfTokenManagerInterface \
                 $csrfTokenManager)",
            constructor,
        )
        .method("resendAction(Request $request): Response", resend_action)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("localeContext", args[2].clone())?;
    this.set("commandBus", args[3].clone())?;
    this.set("authenticationUtils", args[4].clone())?;
    this.set("csrfTokenManager", args[5].clone())?;
    Ok(Value::Null)
}

/// `resendAction()`.
fn resend_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    if !channel
        .call("isAccountVerificationRequired", &[])?
        .is_truthy()
    {
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("router")?
                .call("generate", &[&Value::from("sylius_shop_login")])?],
        );
    }
    let token = construct(
        r"Symfony\Component\Security\Csrf\CsrfToken",
        &[
            &Value::from("resend_verification_email"),
            &php::strval(
                &request
                    .get("request")?
                    .call("get", &[&Value::from("_csrf_token")])?,
            )?,
        ],
    )?;
    if !this
        .get("csrfTokenManager")?
        .call("isTokenValid", &[&token])?
        .is_truthy()
    {
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("router")?
                .call("generate", &[&Value::from("sylius_shop_login")])?],
        );
    }
    let email = this
        .get("authenticationUtils")?
        .call("getLastUsername", &[])?;
    if !same(&Value::from(""), &email) {
        this.get("commandBus")?.call(
            "dispatch",
            &[&construct(
                r"Sylius\Bundle\CoreBundle\Command\Account\ResendVerificationEmail",
                &[
                    &channel.call("getCode", &[])?,
                    &this.get("localeContext")?.call("getLocaleCode", &[])?,
                    &email,
                    &Value::from(true),
                ],
            )?],
        )?;
    }
    let flash_bag = request
        .call("getSession", &[])?
        .call("getBag", &[&Value::from("flashes")])?;
    flash_bag.call(
        "add",
        &[
            &Value::from("success"),
            &Value::from("sylius.user.verification_email_sent"),
        ],
    )?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("router")?
            .call("generate", &[&Value::from("sylius_shop_login")])?],
    )
}
