//! `SymfonyMailerAdapter`.
//!
//! Upstream: sylius/mailer-bundle/src/Bundle/Sender/Adapter/SymfonyMailerAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MailerBundle\Sender\Adapter\SymfonyMailerAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Mailer\Sender\Adapter\AbstractAdapter")
        .implements(&[r"Sylius\Component\Mailer\Sender\Adapter\CcAwareAdapterInterface"])
        .import(&[
            r"Sylius\Component\Mailer\Model\EmailInterface",
            r"Sylius\Component\Mailer\Renderer\RenderedEmail",
            r"Symfony\Component\Mailer\MailerInterface",
        ])
        .property("private MailerInterface $mailer")
        .method("__construct(MailerInterface $mailer)", constructor)
        .method(
            "send(\
                 array $recipients, string $senderAddress, string $senderName, RenderedEmail \
                 $renderedEmail, EmailInterface $email, array $data, array $attachments = [], \
                 array $replyTo = []): void",
            send,
        )
        .method(
            "sendWithCC(\
                 array $recipients, string $senderAddress, string $senderName, RenderedEmail \
                 $renderedEmail, EmailInterface $email, array $data, array $attachments = [], \
                 array $replyTo = [], array $ccRecipients = [], array $bccRecipients = []): \
                 void",
            send_with_cc,
        )
        .method(
            "private sendMessage(\
                 RenderedEmail $renderedEmail, string $senderAddress, string $senderName, array \
                 $recipients, array $replyTo, array $attachments, EmailInterface $email, array \
                 $data, array $ccRecipients = [], array $bccRecipients = []): void",
            send_message,
        )
        .method(
            "protected formatRecipients(array $recipients): array",
            format_recipients,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("mailer", args[0].clone())?;
    Ok(Value::Null)
}

/// `send()`.
fn send(this: &Value, args: &[Value]) -> Outcome {
    let recipients = &args[0];
    let sender_address = &args[1];
    let sender_name = &args[2];
    let rendered_email = &args[3];
    let email = &args[4];
    let data = &args[5];
    let attachments = &args[6];
    let reply_to = &args[7];
    this.call(
        "sendMessage",
        &[
            rendered_email,
            sender_address,
            sender_name,
            recipients,
            reply_to,
            attachments,
            email,
            data,
        ],
    )?;
    Ok(Value::Null)
}

/// `sendWithCC()`.
fn send_with_cc(this: &Value, args: &[Value]) -> Outcome {
    let recipients = &args[0];
    let sender_address = &args[1];
    let sender_name = &args[2];
    let rendered_email = &args[3];
    let email = &args[4];
    let data = &args[5];
    let attachments = &args[6];
    let reply_to = &args[7];
    let cc_recipients = &args[8];
    let bcc_recipients = &args[9];
    this.call(
        "sendMessage",
        &[
            rendered_email,
            sender_address,
            sender_name,
            recipients,
            reply_to,
            attachments,
            email,
            data,
            cc_recipients,
            bcc_recipients,
        ],
    )?;
    Ok(Value::Null)
}

/// `sendMessage()`.
fn send_message(this: &Value, args: &[Value]) -> Outcome {
    let rendered_email = &args[0];
    let sender_address = &args[1];
    let sender_name = &args[2];
    let recipients = &args[3];
    let reply_to = &args[4];
    let attachments = &args[5];
    let email = &args[6];
    let data = &args[7];
    let cc_recipients = &args[8];
    let bcc_recipients = &args[9];
    assert::all_string_not_empty(&[recipients])?;
    assert::all_string_not_empty(&[reply_to])?;
    let message = construct(r"Symfony\Component\Mime\Email", &[])?
        .call("subject", &[&rendered_email.call("getSubject", &[])?])?
        .call(
            "from",
            &[&construct(
                r"Symfony\Component\Mime\Address",
                &[sender_address, sender_name],
            )?],
        )?
        .call(
            "to",
            &php::values(&this.call("formatRecipients", &[recipients])?)?
                .iter()
                .collect::<Vec<_>>(),
        )?
        .call(
            "replyTo",
            &php::values(reply_to)?.iter().collect::<Vec<_>>(),
        )?
        .call("html", &[&rendered_email.call("getBody", &[])?])?;
    message.call(
        "addCc",
        &php::values(&this.call("formatRecipients", &[cc_recipients])?)?
            .iter()
            .collect::<Vec<_>>(),
    )?;
    message.call(
        "addBcc",
        &php::values(&this.call("formatRecipients", &[bcc_recipients])?)?
            .iter()
            .collect::<Vec<_>>(),
    )?;
    for (_, attachment) in attachments.pairs()? {
        message.call("attachFromPath", &[&attachment])?;
    }
    let email_send_event = construct(
        r"Sylius\Component\Mailer\Event\EmailSendEvent",
        &[&message, email, data, recipients, reply_to],
    )?;
    match this.get("dispatcher")? {
        Value::Null => Value::Null,
        object => object.call(
            "dispatch",
            &[
                &email_send_event,
                &Value::from("sylius.email_send.pre_send"),
            ],
        )?,
    };
    this.get("mailer")?.call("send", &[&message])?;
    match this.get("dispatcher")? {
        Value::Null => Value::Null,
        object => object.call(
            "dispatch",
            &[
                &email_send_event,
                &Value::from("sylius.email_send.post_send"),
            ],
        )?,
    };
    Ok(Value::Null)
}

/// `formatRecipients()`.
fn format_recipients(_: &Value, args: &[Value]) -> Outcome {
    let recipients = &args[0];
    let mut transformed_recipients = Value::from(PhpArray::new());
    let validator = construct(r"Egulias\EmailValidator\EmailValidator", &[])?;
    for (address_or_key, name_or_address) in recipients.pairs()? {
        if php::is_string(&[&address_or_key])?.is_truthy()
            && validator
                .call(
                    "isValid",
                    &[
                        &address_or_key,
                        &construct(r"Egulias\EmailValidator\Validation\RFCValidation", &[])?,
                    ],
                )?
                .is_truthy()
        {
            php::assign(
                &mut transformed_recipients,
                &[None],
                construct(
                    r"Symfony\Component\Mime\Address",
                    &[&address_or_key, &name_or_address],
                )?,
            )?;
            continue;
        }
        php::assign(
            &mut transformed_recipients,
            &[None],
            name_or_address.clone(),
        )?;
    }
    Ok(transformed_recipients)
}
