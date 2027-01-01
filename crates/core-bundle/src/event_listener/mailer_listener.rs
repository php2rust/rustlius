//! `MailerListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/MailerListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\MailerListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Component\Mailer\Sender\SenderInterface",
            r"Sylius\Component\User\Model\UserInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private SenderInterface $emailSender")
        .property("private ChannelContextInterface $channelContext")
        .property("private LocaleContextInterface $localeContext")
        .method(
            "__construct(\
                 SenderInterface $emailSender, ChannelContextInterface $channelContext, \
                 LocaleContextInterface $localeContext)",
            constructor,
        )
        .method(
            "sendResetPasswordTokenEmail(GenericEvent $event): void",
            send_reset_password_token_email,
        )
        .method(
            "sendVerificationTokenEmail(GenericEvent $event): void",
            send_verification_token_email,
        )
        .method(
            "sendVerificationSuccessEmail(GenericEvent $event): void",
            send_verification_success_email,
        )
        .method(
            "sendUserRegistrationEmail(GenericEvent $event): void",
            send_user_registration_email,
        )
        .method(
            "private sendEmail(UserInterface $user, string $emailCode): void",
            send_email,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailSender", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("localeContext", args[2].clone())?;
    Ok(Value::Null)
}

/// `sendResetPasswordTokenEmail()`.
fn send_reset_password_token_email(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.call(
        "sendEmail",
        &[
            &event.call("getSubject", &[])?,
            &Value::from("reset_password_token"),
        ],
    )?;
    Ok(Value::Null)
}

/// `sendVerificationTokenEmail()`.
fn send_verification_token_email(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.call(
        "sendEmail",
        &[
            &event.call("getSubject", &[])?,
            &Value::from("verification_token"),
        ],
    )?;
    Ok(Value::Null)
}

/// `sendVerificationSuccessEmail()`.
fn send_verification_success_email(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let user = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &user,
        &Value::from(r"Sylius\Component\Core\Model\ShopUserInterface"),
    ])?;
    this.call("sendEmail", &[&user, &Value::from("user_registration")])?;
    Ok(Value::Null)
}

/// `sendUserRegistrationEmail()`.
fn send_user_registration_email(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    assert::is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    if channel
        .call("isAccountVerificationRequired", &[])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let customer = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    let user = customer.call("getUser", &[])?;
    if user.is_null() {
        return Ok(Value::Null);
    }
    let email = customer.call("getEmail", &[])?;
    if !email.is_truthy() {
        return Ok(Value::Null);
    }
    assert::is_instance_of(&[
        &user,
        &Value::from(r"Sylius\Component\Core\Model\ShopUserInterface"),
    ])?;
    this.call("sendEmail", &[&user, &Value::from("user_registration")])?;
    Ok(Value::Null)
}

/// `sendEmail()`.
fn send_email(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let email_code = &args[1];
    let email = user.call("getEmail", &[])?;
    assert::not_null(&[&email])?;
    this.get("emailSender")?.call("send", &[email_code, &Value::from(php_array![email.clone()]), &Value::from(php_array!["user" => user.clone(), "channel" => this.get("channelContext")?.call("getChannel", &[])?, "localeCode" => this.get("localeContext")?.call("getLocaleCode", &[])?])])?;
    Ok(Value::Null)
}
