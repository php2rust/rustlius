//! `TaxonTranslation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy/Model/TaxonTranslation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxonomy\Model\TaxonTranslation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Model\AbstractTranslation")
        .implements(&[
            r"Sylius\Component\Taxonomy\Model\TaxonTranslationInterface",
            "Stringable",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\SlugAwareInterface",
        ])
        .property("protected $id")
        .property("protected $name")
        .property("protected $slug")
        .property("protected $description")
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getSlug(): ?string", "slug")
        .setter("setSlug(?string $slug): void", "slug")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .register();
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}
