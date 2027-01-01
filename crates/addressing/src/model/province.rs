//! `Province`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Model/Province.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Model\Province";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Addressing\Model\ProvinceInterface",
            "Stringable",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $code")
        .property("protected $name")
        .property("protected $abbreviation")
        .property("protected $country")
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getAbbreviation(): ?string", "abbreviation")
        .setter(
            "setAbbreviation(?string $abbreviation): void",
            "abbreviation",
        )
        .getter("getCountry(): ?CountryInterface", "country")
        .setter("setCountry(?CountryInterface $country): void", "country")
        .register();
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}
