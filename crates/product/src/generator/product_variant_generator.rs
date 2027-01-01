//! `ProductVariantGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Generator/ProductVariantGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Generator\ProductVariantGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Product\Generator\ProductVariantGeneratorInterface"])
        .import(&[
            r"Sylius\Component\Product\Checker\ProductVariantsParityCheckerInterface",
            r"Sylius\Component\Product\Factory\ProductVariantFactoryInterface",
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Component\Product\Model\ProductVariantInterface",
        ])
        .property("private CartesianSetBuilder $setBuilder")
        .property("private ProductVariantFactoryInterface $productVariantFactory")
        .property("private ProductVariantsParityCheckerInterface $variantsParityChecker")
        .method(
            "__construct(\
                 ProductVariantFactoryInterface $productVariantFactory, \
                 ProductVariantsParityCheckerInterface $variantsParityChecker)",
            constructor,
        )
        .method("generate(ProductInterface $product): void", generate)
        .method(
            "private createVariant(\
                 ProductInterface $product, array $optionMap, mixed $permutation): \
                 ProductVariantInterface",
            create_variant,
        )
        .method(
            "private addOptionValue(\
                 ProductVariantInterface $variant, array $optionMap, mixed $permutation): void",
            add_option_value,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantFactory", args[0].clone())?;
    this.set("variantsParityChecker", args[1].clone())?;
    this.set(
        "setBuilder",
        construct(
            r"Sylius\Component\Product\Generator\CartesianSetBuilder",
            &[],
        )?,
    )?;
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    if !product.call("hasOptions", &[])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Product\Exception\ProductWithoutOptionsException",
            &[],
        )?);
    }
    let mut option_set = Value::from(PhpArray::new());
    let mut option_map = Value::from(PhpArray::new());
    for (key, option) in product.call("getOptions", &[])?.pairs()? {
        for (_, value) in option.call("getValues", &[])?.pairs()? {
            php::assign(
                &mut option_set,
                &[Some(key.clone()), None],
                value.call("getCode", &[])?,
            )?;
            php::assign(
                &mut option_map,
                &[Some(value.call("getCode", &[])?)],
                value.clone(),
            )?;
        }
    }
    if !option_set.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Product\Exception\ProductWithoutOptionsValuesException",
            &[],
        )?);
    }
    let permutations = this.get("setBuilder")?.call("build", &[&option_set])?;
    for (_, permutation) in permutations.pairs()? {
        let variant = this.call("createVariant", &[product, &option_map, &permutation])?;
        if !this
            .get("variantsParityChecker")?
            .call("checkParity", &[&variant, product])?
            .is_truthy()
        {
            product.call("addVariant", &[&variant])?;
        }
    }
    Ok(Value::Null)
}

/// `createVariant()`.
fn create_variant(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let option_map = &args[1];
    let permutation = &args[2];
    let variant = this
        .get("productVariantFactory")?
        .call("createForProduct", &[product])?;
    this.call("addOptionValue", &[&variant, option_map, permutation])?;
    Ok(variant)
}

/// `addOptionValue()`.
fn add_option_value(_: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    let option_map = &args[1];
    let permutation = &args[2];
    if !php::is_array(&[permutation])?.is_truthy() {
        variant.call("addOptionValue", &[&option_map.item(permutation)?])?;
        return Ok(Value::Null);
    }
    for (_, code) in permutation.pairs()? {
        variant.call("addOptionValue", &[&option_map.item(&code)?])?;
    }
    Ok(Value::Null)
}
