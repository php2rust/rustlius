//! `DefaultSettingsProvider`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Provider/DefaultSettingsProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Provider\DefaultSettingsProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Mailer\Provider\DefaultSettingsProviderInterface"])
        .property("private string $senderName")
        .property("private string $senderAddress")
        .method(
            "__construct(string $senderName, string $senderAddress)",
            constructor,
        )
        .getter("getSenderName(): string", "senderName")
        .getter("getSenderAddress(): string", "senderAddress")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("senderName", args[0].clone())?;
    this.set("senderAddress", args[1].clone())?;
    Ok(Value::Null)
}
