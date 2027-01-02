//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\ProductBundle\Attribute\AsProductVariantResolver",
        &[],
        &[(
            "SERVICE_TAG",
            Value::from("sylius.product_variant_resolver"),
        )],
    );
    constants(
        r"Sylius\Bundle\ProductBundle\Doctrine\ORM\Query\AST\Function\AbstractJsonFunctionNode",
        &[],
        &[("FUNCTION_NAME", Value::Null)],
    );
    constants(
        r"Sylius\Bundle\ProductBundle\Doctrine\ORM\Query\AST\Function\JsonbArrayElementsText",
        &[],
        &[("FUNCTION_NAME", Value::from("JSONB_ARRAY_ELEMENTS_TEXT"))],
    );
}
