//! `CustomerGroup`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Customer/Model/CustomerGroup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Customer\Model\CustomerGroup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Customer\Model\CustomerGroupInterface",
            "Stringable",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $code")
        .property("protected $name")
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .register();
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}
