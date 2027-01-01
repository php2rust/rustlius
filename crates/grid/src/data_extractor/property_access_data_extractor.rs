//! `PropertyAccessDataExtractor`.
//!
//! Upstream: sylius/grid-bundle/src/Component/DataExtractor/PropertyAccessDataExtractor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\DataExtractor\PropertyAccessDataExtractor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\DataExtractor\DataExtractorInterface"])
        .import(&[
            r"Sylius\Component\Grid\Definition\Field",
            r"Symfony\Component\PropertyAccess\PropertyAccessorInterface",
        ])
        .property("private PropertyAccessorInterface $propertyAccessor")
        .setter(
            "__construct(PropertyAccessorInterface $propertyAccessor)",
            "propertyAccessor",
        )
        .method("get(Field $field, $data)", get)
        .register();
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let data = &args[1];
    this.get("propertyAccessor")?
        .call("getValue", &[data, &field.call("getPath", &[])?])
}
