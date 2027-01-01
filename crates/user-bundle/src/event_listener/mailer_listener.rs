//! `MailerListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/EventListener/MailerListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\EventListener\MailerListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Mailer\Sender\SenderInterface",
            r"Sylius\Component\User\Model\UserInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("protected SenderInterface $emailSender")
        .method("__construct(SenderInterface $emailSender)", constructor)
        .method(
            "sendResetPasswordTokenEmail(GenericEvent $event): void",
            send_reset_password_token_email,
        )
        .method(
            "sendVerificationTokenEmail(GenericEvent $event): void",
            send_verification_token_email,
        )
        .method(
            "protected sendEmail(UserInterface $user, string $emailCode): void",
            send_email,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailSender", args[0].clone())?;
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

/// `sendEmail()`.
fn send_email(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let email_code = &args[1];
    let email = user.call("getEmail", &[])?;
    assert::not_null(&[&email])?;
    this.get("emailSender")?.call(
        "send",
        &[
            email_code,
            &Value::from(php_array![email.clone()]),
            &Value::from(php_array!["user" => user.clone()]),
        ],
    )?;
    Ok(Value::Null)
}
