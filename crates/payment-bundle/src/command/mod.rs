//! `sylius/sylius src/Sylius/Bundle/PaymentBundle/Command`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Command

pub mod offline;

use php_class::prelude::*;

/// Adds the members of `PaymentRequestHashAwareTrait`.
pub fn payment_request_hash_aware(class: Class) -> Class {
    class
        .property("protected ?string $hash")
        .getter("getHash(): string", "hash")
        .method("setHash(string $hash): void", set_hash)
}

/// `setHash()`.
fn set_hash(this: &Value, args: &[Value]) -> Outcome {
    this.set("hash", args[0].clone())?;
    Ok(Value::Null)
}

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    offline::declare();
}
