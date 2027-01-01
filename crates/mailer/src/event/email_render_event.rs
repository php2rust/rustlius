//! `EmailRenderEvent`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Event/EmailRenderEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Event\EmailRenderEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .import(&[r"Sylius\Component\Mailer\Renderer\RenderedEmail"])
        .property("protected RenderedEmail $renderedEmail")
        .property("protected array $recipients")
        .method(
            "__construct(RenderedEmail $renderedEmail, array $recipients = [])",
            constructor,
        )
        .getter("getRenderedEmail(): RenderedEmail", "renderedEmail")
        .setter(
            "setRenderedEmail(RenderedEmail $renderedEmail): void",
            "renderedEmail",
        )
        .getter("getRecipients(): array", "recipients")
        .setter("setRecipients(array $recipients): void", "recipients")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("renderedEmail", args[0].clone())?;
    this.set("recipients", args[1].clone())?;
    Ok(Value::Null)
}
