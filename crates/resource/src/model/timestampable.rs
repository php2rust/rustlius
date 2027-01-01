//! `TimestampableTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Model/TimestampableTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn timestampable(class: Class) -> Class {
    class
        .property("protected $createdAt")
        .property("protected $updatedAt")
        .getter(r"getCreatedAt(): ?\DateTimeInterface", "createdAt")
        .setter(
            r"setCreatedAt(?\DateTimeInterface $createdAt): void",
            "createdAt",
        )
        .getter(r"getUpdatedAt(): ?\DateTimeInterface", "updatedAt")
        .setter(
            r"setUpdatedAt(?\DateTimeInterface $updatedAt): void",
            "updatedAt",
        )
}
