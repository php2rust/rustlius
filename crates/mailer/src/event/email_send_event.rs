//! `EmailSendEvent`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Event/EmailSendEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Event\EmailSendEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .import(&[r"Sylius\Component\Mailer\Model\EmailInterface"])
        .property("protected mixed $message")
        .property("protected EmailInterface $email")
        .property("protected array $data")
        .property("protected array $recipients")
        .property("protected array $replyTo")
        .method(
            "__construct(\
                 mixed $message, EmailInterface $email, array $data, array $recipients = [], \
                 array $replyTo = [])",
            constructor,
        )
        .getter("getRecipients(): array", "recipients")
        .getter("getEmail(): EmailInterface", "email")
        .getter("getMessage(): mixed", "message")
        .getter("getData(): array", "data")
        .getter("getReplyTo(): array", "replyTo")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("message", args[0].clone())?;
    this.set("email", args[1].clone())?;
    this.set("data", args[2].clone())?;
    this.set("recipients", args[3].clone())?;
    this.set("replyTo", args[4].clone())?;
    Ok(Value::Null)
}
