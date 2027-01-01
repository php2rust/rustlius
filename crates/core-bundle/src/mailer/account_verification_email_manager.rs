//! `AccountVerificationEmailManager`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Mailer/AccountVerificationEmailManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Mailer\AccountVerificationEmailManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Mailer\AccountVerificationEmailManagerInterface"])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Component\Mailer\Sender\SenderInterface",
            r"Sylius\Component\User\Model\UserInterface",
        ])
        .property("private SenderInterface $emailSender")
        .method("__construct(SenderInterface $emailSender)", constructor)
        .method(
            "sendAccountVerificationEmail(\
                 UserInterface $user, ChannelInterface $channel, string $localeCode): void",
            send_account_verification_email,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailSender", args[0].clone())?;
    Ok(Value::Null)
}

/// `sendAccountVerificationEmail()`.
fn send_account_verification_email(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let channel = &args[1];
    let locale_code = &args[2];
    this.get("emailSender")?.call("send", &[&Value::from("account_verification"), &Value::from(php_array![user.call("getEmail", &[])?]), &Value::from(php_array!["user" => user.clone(), "localeCode" => locale_code.clone(), "channel" => channel.clone()])])?;
    Ok(Value::Null)
}
