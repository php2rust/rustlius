//! `CustomerEmailUpdaterListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/CustomerEmailUpdaterListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\CustomerEmailUpdaterListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\SectionResolver\SectionProviderInterface",
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\User\Security\Generator\GeneratorInterface",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
        ])
        .property("private GeneratorInterface $tokenGenerator")
        .property("private ChannelContextInterface $channelContext")
        .property("private EventDispatcherInterface $eventDispatcher")
        .property("private RequestStack $requestStack")
        .property("private SectionProviderInterface $uriBasedSectionContext")
        .property("private TokenStorageInterface $tokenStorage")
        .method(
            "__construct(\
                 GeneratorInterface $tokenGenerator, ChannelContextInterface $channelContext, \
                 EventDispatcherInterface $eventDispatcher, RequestStack $requestStack, \
                 SectionProviderInterface $uriBasedSectionContext, TokenStorageInterface \
                 $tokenStorage)",
            constructor,
        )
        .method(
            "eraseVerification(GenericEvent $event): void",
            erase_verification,
        )
        .method(
            "sendVerificationEmail(GenericEvent $event): void",
            send_verification_email,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("tokenGenerator", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("eventDispatcher", args[2].clone())?;
    this.set("requestStack", args[3].clone())?;
    this.set("uriBasedSectionContext", args[4].clone())?;
    this.set("tokenStorage", args[5].clone())?;
    Ok(Value::Null)
}

/// `eraseVerification()`.
fn erase_verification(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !this
        .get("uriBasedSectionContext")?
        .call("getSection", &[])?
        .is_a(r"Sylius\Bundle\ShopBundle\SectionResolver\ShopSection")
    {
        return Ok(Value::Null);
    }
    let customer = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    let user = customer.call("getUser", &[])?;
    assert::is_instance_of(&[
        &user,
        &Value::from(r"Sylius\Component\Core\Model\ShopUserInterface"),
    ])?;
    if !same(
        &customer.call("getEmail", &[])?,
        &user.call("getUsername", &[])?,
    ) {
        user.call("setVerifiedAt", &[&Value::Null])?;
        let channel = this.get("channelContext")?.call("getChannel", &[])?;
        if channel
            .call("isAccountVerificationRequired", &[])?
            .is_truthy()
        {
            let token = this.get("tokenGenerator")?.call("generate", &[])?;
            user.call("setEmailVerificationToken", &[&token])?;
            user.call("setEnabled", &[&Value::from(false)])?;
            this.get("tokenStorage")?
                .call("setToken", &[&Value::Null])?;
        }
    }
    Ok(Value::Null)
}

/// `sendVerificationEmail()`.
fn send_verification_email(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !this
        .get("uriBasedSectionContext")?
        .call("getSection", &[])?
        .is_a(r"Sylius\Bundle\ShopBundle\SectionResolver\ShopSection")
    {
        return Ok(Value::Null);
    }
    let customer = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    let user = customer.call("getUser", &[])?;
    assert::is_instance_of(&[
        &user,
        &Value::from(r"Sylius\Component\Core\Model\ShopUserInterface"),
    ])?;
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    if !channel
        .call("isAccountVerificationRequired", &[])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    if !user.call("isEnabled", &[])?.is_truthy()
        && !user.call("isVerified", &[])?.is_truthy()
        && !user.call("getEmailVerificationToken", &[])?.is_null()
    {
        this.get("eventDispatcher")?.call(
            "dispatch",
            &[
                &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[&user])?,
                &Value::from("sylius.user.email_verification.token"),
            ],
        )?;
        let flash_bag = call_static(
            r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
            "getFlashBag",
            &[&this.get("requestStack")?],
        )?;
        flash_bag.call(
            "add",
            &[
                &Value::from("success"),
                &Value::from("sylius.user.verify_email_request"),
            ],
        )?;
    }
    Ok(Value::Null)
}
