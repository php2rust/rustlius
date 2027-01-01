//! `SendContactRequestHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/SendContactRequestHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\SendContactRequestHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\SendContactRequest",
            r"Sylius\Bundle\CoreBundle\Mailer\ContactEmailManagerInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
        ])
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private ContactEmailManagerInterface $contactEmailManager")
        .method(
            "__construct(\
                 ChannelRepositoryInterface $channelRepository, ContactEmailManagerInterface \
                 $contactEmailManager)",
            constructor,
        )
        .method("__invoke(SendContactRequest $command): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("contactEmailManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&command.get("channelCode")?])?;
    if channel.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\ChannelNotFoundException",
            &[&command.get("channelCode")?],
        )?);
    }
    let email = command.get("email")?;
    assert::not_null(&[&email])?;
    this.get("contactEmailManager")?.call(
        "sendContactRequest",
        &[
            &Value::from(
                php_array!["email" => email.clone(), "message" => command.get("message")?],
            ),
            &Value::from(php_array![channel.call("getContactEmail", &[])?]),
            &channel,
            &command.get("localeCode")?,
        ],
    )?;
    Ok(Value::Null)
}
