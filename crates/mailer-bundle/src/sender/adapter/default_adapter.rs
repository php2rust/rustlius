//! `DefaultAdapter`.
//!
//! Upstream: sylius/mailer-bundle/src/Bundle/Sender/Adapter/DefaultAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MailerBundle\Sender\Adapter\DefaultAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Mailer\Sender\Adapter\AbstractAdapter")
        .import(&[
            r"Sylius\Component\Mailer\Model\EmailInterface",
            r"Sylius\Component\Mailer\Renderer\RenderedEmail",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
        ])
        .setter(
            "__construct(?EventDispatcherInterface $dispatcher = null)",
            "dispatcher",
        )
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
        .register();
}

/// `send()`.
fn send(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        "RuntimeException",
        &[&php::sprintf(&[
            &Value::from(
                "You need to configure an adapter to send the email. Take a look at %s \
                 (requires \"symfony/mailer\" library).",
            ),
            &Value::from(r"Sylius\Bundle\MailerBundle\Sender\Adapter\SymfonyMailerAdapter"),
        ])?],
    )?)
}

/// `sendWithCC()`.
fn send_with_cc(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        "RuntimeException",
        &[&php::sprintf(&[
            &Value::from(
                "You need to configure an adapter to send the email. Take a look at %s \
                 (requires \"symfony/mailer\" library).",
            ),
            &Value::from(r"Sylius\Bundle\MailerBundle\Sender\Adapter\SymfonyMailerAdapter"),
        ])?],
    )?)
}
