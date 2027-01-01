//! `AvailableProductOptionValuesResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Resolver/AvailableProductOptionValuesResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Resolver\AvailableProductOptionValuesResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Product\Resolver\AvailableProductOptionValuesResolverInterface",
        ])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Component\Product\Model\ProductOptionInterface",
        ])
        .method(
            "resolve(\
                 ProductInterface $product, ProductOptionInterface $productOption): Collection",
            resolve,
        )
        .register();
}

/// `resolve()`.
fn resolve(_: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let product_option = &args[1];
    if !product.call("hasOption", &[product_option])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "Cannot resolve available product option values. Option \"%s\" does not belong \
                 to product \"%s\".",
                ),
                &product_option.call("getCode", &[])?,
                &product.call("getCode", &[])?,
            ])?],
        )?);
    }
    product_option.call("getValues", &[])?.call(
        "filter",
        &[&{
            let product = product.clone();
            php::closure(move |args| {
                let product_option_value = &args[0];
                for (_, product_variant) in product.call("getEnabledVariants", &[])?.pairs()? {
                    if product_variant
                        .call("hasOptionValue", &[product_option_value])?
                        .is_truthy()
                    {
                        return Ok(Value::from(true));
                    }
                }
                Ok(Value::from(false))
            })
        }],
    )
}
