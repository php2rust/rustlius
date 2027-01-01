//! `Sender`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Sender/Sender.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Sender\Sender";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Mailer\Sender\SenderInterface"])
        .import(&[
            r"Sylius\Component\Mailer\Modifier\EmailModifierInterface",
            r"Sylius\Component\Mailer\Provider\DefaultSettingsProviderInterface",
            r"Sylius\Component\Mailer\Provider\EmailProviderInterface",
            r"Sylius\Component\Mailer\Renderer\Adapter\AdapterInterface",
        ])
        .property("private AdapterInterface $rendererAdapter")
        .property(
            r"private \Sylius\Component\Mailer\Sender\Adapter\AdapterInterface $senderAdapter",
        )
        .property("private EmailProviderInterface $provider")
        .property("private DefaultSettingsProviderInterface $defaultSettingsProvider")
        .property("private ?EmailModifierInterface $emailModifier")
        .method(
            "__construct(\
                 AdapterInterface $rendererAdapter, \
                 \\Sylius\\Component\\Mailer\\Sender\\Adapter\\AdapterInterface $senderAdapter, \
                 EmailProviderInterface $provider, DefaultSettingsProviderInterface \
                 $defaultSettingsProvider, ?EmailModifierInterface $emailModifier = null)",
            constructor,
        )
        .method(
            "send(\
                 string $code, array $recipients, array $data = [], array $attachments = [], \
                 array $replyTo = [], ?array $ccRecipients = null, \
                 ?array $bccRecipients = null): void",
            send,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("rendererAdapter", args[0].clone())?;
    this.set("senderAdapter", args[1].clone())?;
    this.set("provider", args[2].clone())?;
    this.set("defaultSettingsProvider", args[3].clone())?;
    this.set("emailModifier", args[4].clone())?;
    if this.get("emailModifier")?.is_null() {
        php::trigger_error(&[&Value::from(
            "Not passing EmailModifierInterface is deprecated since 2.1 and will not be \
                 possible in 3.0",
        )])?;
    }
    Ok(Value::Null)
}

/// `send()`.
fn send(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let recipients = &args[1];
    let data = &args[2];
    let attachments = &args[3];
    let reply_to = &args[4];
    assert::all_string_not_empty(&[recipients])?;
    let mut email = this.get("provider")?.call("getEmail", &[code])?;
    if !this.get("emailModifier")?.is_null() {
        email = this.get("emailModifier")?.call("modify", &[&email, data])?;
    }
    if !email.call("isEnabled", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let sender_address = match email.call("getSenderAddress", &[])? {
        value if value.is_truthy() => value,
        _ => this
            .get("defaultSettingsProvider")?
            .call("getSenderAddress", &[])?,
    };
    let sender_name = match email.call("getSenderName", &[])? {
        value if value.is_truthy() => value,
        _ => this
            .get("defaultSettingsProvider")?
            .call("getSenderName", &[])?,
    };
    let rendered_email = this
        .get("rendererAdapter")?
        .call("render", &[&email, data])?;
    if !args[5].is_null()
        && this
            .get("senderAdapter")?
            .is_a(r"Sylius\Component\Mailer\Sender\Adapter\CcAwareAdapterInterface")
    {
        let cc_recipients = &args[5];
        let bcc_recipients = match &args[6] {
            Value::Null => Value::from(PhpArray::new()),
            value => value.clone(),
        };
        this.get("senderAdapter")?.call(
            "sendWithCC",
            &[
                recipients,
                &sender_address,
                &sender_name,
                &rendered_email,
                &email,
                data,
                attachments,
                reply_to,
                cc_recipients,
                &bcc_recipients,
            ],
        )?;
        return Ok(Value::Null);
    }
    this.get("senderAdapter")?.call(
        "send",
        &[
            recipients,
            &sender_address,
            &sender_name,
            &rendered_email,
            &email,
            data,
            attachments,
            reply_to,
        ],
    )?;
    Ok(Value::Null)
}
