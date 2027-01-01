//! `EmailProvider`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Provider/EmailProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Provider\EmailProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Mailer\Provider\EmailProviderInterface"])
        .import(&[
            r"Sylius\Component\Mailer\Factory\EmailFactoryInterface",
            r"Sylius\Component\Mailer\Model\EmailInterface",
        ])
        .property("private EmailFactoryInterface $emailFactory")
        .property("private array $configuration")
        .method(
            "__construct(EmailFactoryInterface $emailFactory, array $configuration)",
            constructor,
        )
        .method("getEmail(string $code): EmailInterface", get_email)
        .method(
            "private getEmailFromConfiguration(string $code): EmailInterface",
            get_email_from_configuration,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailFactory", args[0].clone())?;
    this.set("configuration", args[1].clone())?;
    Ok(Value::Null)
}

/// `getEmail()`.
fn get_email(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    this.call("getEmailFromConfiguration", &[code])
}

/// `getEmailFromConfiguration()`.
fn get_email_from_configuration(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    assert::key_exists(&[
        &this.get("configuration")?,
        code,
        &php::sprintf(&[&Value::from("Email with code \"%s\" does not exist!"), code])?,
    ])?;
    let email = this.get("emailFactory")?.call("createNew", &[])?;
    let configuration = this.get("configuration")?.item(code)?;
    email.call("setCode", &[code])?;
    if configuration.has_item(&Value::from("subject"))? {
        email.call(
            "setSubject",
            &[&configuration.item(&Value::from("subject"))?],
        )?;
    }
    email.call(
        "setTemplate",
        &[&configuration.item(&Value::from("template"))?],
    )?;
    if configuration.has_item(&Value::from("enabled"))?
        && same(
            &Value::from(false),
            &configuration.item(&Value::from("enabled"))?,
        )
    {
        email.call("setEnabled", &[&Value::from(false)])?;
    }
    if configuration
        .item(&Value::from("sender"))?
        .has_item(&Value::from("name"))?
    {
        email.call(
            "setSenderName",
            &[&configuration
                .item(&Value::from("sender"))?
                .item(&Value::from("name"))?],
        )?;
    }
    if configuration
        .item(&Value::from("sender"))?
        .has_item(&Value::from("address"))?
    {
        email.call(
            "setSenderAddress",
            &[&configuration
                .item(&Value::from("sender"))?
                .item(&Value::from("address"))?],
        )?;
    }
    Ok(email)
}
