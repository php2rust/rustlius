//! `Reviewer`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Review/Model/Reviewer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Review\Model\Reviewer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Review\Model\ReviewerInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $email")
        .property("protected $firstName")
        .property("protected $lastName")
        .getter("getId()", "id")
        .getter("getEmail(): ?string", "email")
        .setter("setEmail(?string $email): void", "email")
        .getter("getFirstName(): ?string", "firstName")
        .setter("setFirstName(?string $firstName): void", "firstName")
        .getter("getLastName(): ?string", "lastName")
        .setter("setLastName(?string $lastName): void", "lastName")
        .register();
}
