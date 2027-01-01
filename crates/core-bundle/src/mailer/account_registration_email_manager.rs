//! `AccountRegistrationEmailManager`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Mailer/AccountRegistrationEmailManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Mailer\AccountRegistrationEmailManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Mailer\AccountRegistrationEmailManagerInterface"])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Component\Mailer\Sender\SenderInterface",
            r"Sylius\Component\User\Model\UserInterface",
        ])
        .property("private SenderInterface $emailSender")
        .method("__construct(SenderInterface $emailSender)", constructor)
        .method(
            "sendAccountRegistrationEmail(\
                 UserInterface $user, ChannelInterface $channel, string $localeCode): void",
            send_account_registration_email,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailSender", args[0].clone())?;
    Ok(Value::Null)
}

/// `sendAccountRegistrationEmail()`.
fn send_account_registration_email(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let channel = &args[1];
    let locale_code = &args[2];
    this.get("emailSender")?.call("send", &[&Value::from("user_registration"), &Value::from(php_array![user.call("getEmail", &[])?]), &Value::from(php_array!["user" => user.clone(), "localeCode" => locale_code.clone(), "channel" => channel.clone()]), &Value::from(PhpArray::new()), &Value::from(php_array![user.call("getEmail", &[])?])])?;
    Ok(Value::Null)
}
