//! `ProductVariantsMapExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig/ProductVariantsMapExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Twig\ProductVariantsMapExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[
            r"Sylius\Component\Core\Provider\ProductVariantMap\ProductVariantsMapProviderInterface",
        ])
        .property("private ProductVariantsMapProviderInterface $productVariantsMapProvider")
        .method(
            "__construct(ProductVariantsMapProviderInterface $productVariantsMapProvider)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantsMapProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_product_variants_map"),
            &Value::from(php_array![
                this.get("productVariantsMapProvider")?,
                "provide"
            ])
        ]
    )?]))
}
