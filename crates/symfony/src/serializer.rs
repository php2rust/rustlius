//! The trait of the normalizers that use the serializer.
//!
//! Upstream: symfony/serializer Normalizer/NormalizerAwareTrait.php

use php_class::prelude::*;

/// `use NormalizerAwareTrait`.
#[must_use]
pub fn normalizer_aware(class: Class) -> Class {
    class.property("protected mixed $normalizer = null").method(
        "setNormalizer($normalizer): void",
        |this, args| {
            this.set("normalizer", args[0].clone())?;
            Ok(Value::Null)
        },
    )
}
