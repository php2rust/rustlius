//! `InForProductScopeVariantChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Checker/InForProductScopeVariantChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\InForProductScopeVariantChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\VariantInScopeCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ProductVariantInterface",
            r"Sylius\Component\Promotion\Model\CatalogPromotionScopeInterface",
        ])
        .method(
            "inScope(\
                 CatalogPromotionScopeInterface $scope, ProductVariantInterface \
                 $productVariant): bool",
            in_scope,
        )
        .register();
}

/// `inScope()`.
fn in_scope(_: &Value, args: &[Value]) -> Outcome {
    let scope = &args[0];
    let product_variant = &args[1];
    let configuration = scope.call("getConfiguration", &[])?;
    assert::key_exists(&[
        &configuration,
        &Value::from("products"),
        &Value::from("This rule should have configured products"),
    ])?;
    let variant_product_code = product_variant
        .call("getProduct", &[])?
        .call("getCode", &[])?;
    php::in_array(&[
        &variant_product_code,
        &scope
            .call("getConfiguration", &[])?
            .item(&Value::from("products"))?,
        &Value::from(true),
    ])
}
