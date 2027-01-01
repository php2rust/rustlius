//! `RenderedEmail`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Renderer/RenderedEmail.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Renderer\RenderedEmail";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("protected string $subject")
        .property("protected string $body")
        .method("__construct(string $subject, string $body)", constructor)
        .getter("getSubject(): string", "subject")
        .setter("setSubject(string $subject): void", "subject")
        .getter("getBody(): string", "body")
        .setter("setBody(string $body): void", "body")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("subject", args[0].clone())?;
    this.set("body", args[1].clone())?;
    Ok(Value::Null)
}
