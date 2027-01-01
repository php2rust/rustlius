//! `Email`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Model/Email.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Model\Email";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Mailer\Model\EmailInterface"])
        .property("private string|int|null $id = null")
        .property("private ?string $code = null")
        .property("private bool $enabled = true")
        .property("private ?string $subject = null")
        .property("private ?string $content = null")
        .property("private ?string $template = null")
        .property("private ?string $senderName = null")
        .property("private ?string $senderAddress = null")
        .getter("getId(): string|int|null", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(string $code): void", "code")
        .getter("isEnabled(): bool", "enabled")
        .setter("setEnabled(bool $enabled): void", "enabled")
        .method("enable(): void", enable)
        .method("disable(): void", disable)
        .getter("getSubject(): ?string", "subject")
        .setter("setSubject(string $subject): void", "subject")
        .getter("getContent(): ?string", "content")
        .setter("setContent(string $content): void", "content")
        .getter("getTemplate(): ?string", "template")
        .setter("setTemplate(string $template): void", "template")
        .getter("getSenderName(): ?string", "senderName")
        .setter("setSenderName(string $senderName): void", "senderName")
        .getter("getSenderAddress(): ?string", "senderAddress")
        .setter(
            "setSenderAddress(string $senderAddress): void",
            "senderAddress",
        )
        .register();
}

/// `enable()`.
fn enable(this: &Value, _: &[Value]) -> Outcome {
    this.set("enabled", Value::from(true))?;
    Ok(Value::Null)
}

/// `disable()`.
fn disable(this: &Value, _: &[Value]) -> Outcome {
    this.set("enabled", Value::from(false))?;
    Ok(Value::Null)
}
