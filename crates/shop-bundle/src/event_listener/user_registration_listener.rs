//! `UserRegistrationListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/UserRegistrationListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\UserRegistrationListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Model\ShopUserInterface",
            r"Sylius\Component\User\Security\Generator\GeneratorInterface",
            r"Symfony\Bundle\SecurityBundle\Security",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private ObjectManager $userManager")
        .property("private GeneratorInterface $tokenGenerator")
        .property("private EventDispatcherInterface $eventDispatcher")
        .property("private ChannelContextInterface $channelContext")
        .property("private Security $security")
        .property("private string $firewallContextName")
        .method(
            "__construct(\
                 ObjectManager $userManager, GeneratorInterface $tokenGenerator, \
                 EventDispatcherInterface $eventDispatcher, ChannelContextInterface \
                 $channelContext, Security $security, string $firewallContextName)",
            constructor,
        )
        .method(
            "handleUserVerification(GenericEvent $event): void",
            handle_user_verification,
        )
        .method(
            "private sendVerificationEmail(ShopUserInterface $user): void",
            send_verification_email,
        )
        .method(
            "private enableAndLogin(ShopUserInterface $user): void",
            enable_and_login,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userManager", args[0].clone())?;
    this.set("tokenGenerator", args[1].clone())?;
    this.set("eventDispatcher", args[2].clone())?;
    this.set("channelContext", args[3].clone())?;
    this.set("security", args[4].clone())?;
    this.set("firewallContextName", args[5].clone())?;
    Ok(Value::Null)
}

/// `handleUserVerification()`.
fn handle_user_verification(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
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
        this.call("enableAndLogin", &[&user])?;
        return Ok(Value::Null);
    }
    this.call("sendVerificationEmail", &[&user])?;
    Ok(Value::Null)
}

/// `sendVerificationEmail()`.
fn send_verification_email(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let token = this.get("tokenGenerator")?.call("generate", &[])?;
    user.call("setEmailVerificationToken", &[&token])?;
    this.get("userManager")?.call("persist", &[user])?;
    this.get("userManager")?.call("flush", &[])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[user])?,
            &Value::from("sylius.user.email_verification.token"),
        ],
    )?;
    Ok(Value::Null)
}

/// `enableAndLogin()`.
fn enable_and_login(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    user.call("setEnabled", &[&Value::from(true)])?;
    this.get("userManager")?.call("persist", &[user])?;
    this.get("userManager")?.call("flush", &[])?;
    this.get("security")?.call(
        "login",
        &[
            user,
            &Value::from("form_login"),
            &this.get("firewallContextName")?,
        ],
    )?;
    Ok(Value::Null)
}
