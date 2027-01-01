//! `PaymentMethodTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Model/PaymentMethodTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Model\PaymentMethodTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Model\AbstractTranslation")
        .implements(&[
            r"Sylius\Component\Payment\Model\PaymentMethodTranslationInterface",
            "Stringable",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $name")
        .property("protected $description")
        .property("protected $instructions")
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .getter("getInstructions(): ?string", "instructions")
        .setter(
            "setInstructions(?string $instructions): void",
            "instructions",
        )
        .register();
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}
