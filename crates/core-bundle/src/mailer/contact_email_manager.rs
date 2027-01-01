//! `ContactEmailManager`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Mailer/ContactEmailManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Mailer\ContactEmailManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Mailer\ContactEmailManagerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Mailer\Sender\SenderInterface",
        ])
        .property("private SenderInterface $emailSender")
        .method("__construct(SenderInterface $emailSender)", constructor)
        .method(
            "sendContactRequest(\
                 array $data, array $recipients, ChannelInterface $channel, string \
                 $localeCode): void",
            send_contact_request,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailSender", args[0].clone())?;
    Ok(Value::Null)
}

/// `sendContactRequest()`.
fn send_contact_request(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let recipients = &args[1];
    let channel = &args[2];
    let locale_code = &args[3];
    this.get("emailSender")?.call("send", &[&Value::from("contact_request"), recipients, &Value::from(php_array!["data" => data.clone(), "channel" => channel.clone(), "localeCode" => locale_code.clone()]), &Value::from(PhpArray::new()), &Value::from(php_array![data.item(&Value::from("email"))?])])?;
    Ok(Value::Null)
}
