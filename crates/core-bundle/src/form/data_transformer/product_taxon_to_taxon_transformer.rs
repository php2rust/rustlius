//! `ProductTaxonToTaxonTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/DataTransformer/ProductTaxonToTaxonTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\DataTransformer\ProductTaxonToTaxonTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Model\ProductTaxonInterface",
            r"Sylius\Component\Core\Model\TaxonInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $productTaxonFactory")
        .property("private RepositoryInterface $productTaxonRepository")
        .property("private ProductInterface $product")
        .method(
            "__construct(\
                 FactoryInterface $productTaxonFactory, RepositoryInterface \
                 $productTaxonRepository, ProductInterface $product)",
            constructor,
        )
        .method("transform(mixed $value): ?TaxonInterface", transform)
        .method(
            "reverseTransform(mixed $value): ?ProductTaxonInterface",
            reverse_transform,
        )
        .method(
            "private assertTransformationValueType(mixed $value, string $expectedType): void",
            assert_transformation_value_type,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productTaxonFactory", args[0].clone())?;
    this.set("productTaxonRepository", args[1].clone())?;
    this.set("product", args[2].clone())?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() {
        return Ok(Value::Null);
    }
    this.call(
        "assertTransformationValueType",
        &[
            value,
            &Value::from(r"Sylius\Component\Core\Model\ProductTaxonInterface"),
        ],
    )?;
    value.call("getTaxon", &[])
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() {
        return Ok(Value::Null);
    }
    this.call(
        "assertTransformationValueType",
        &[
            value,
            &Value::from(r"Sylius\Component\Core\Model\TaxonInterface"),
        ],
    )?;
    let mut product_taxon = this.get("productTaxonRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["taxon" => value.clone(), "product" => this.get("product")?],
        )],
    )?;
    if product_taxon.is_null() {
        product_taxon = this.get("productTaxonFactory")?.call("createNew", &[])?;
        product_taxon.call("setProduct", &[&this.get("product")?])?;
        product_taxon.call("setTaxon", &[value])?;
    }
    Ok(product_taxon)
}

/// `assertTransformationValueType()`.
fn assert_transformation_value_type(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let expected_type = &args[1];
    if !value.is_a(&expected_type.text()?) {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\TransformationFailedException",
            &[&php::sprintf(&[
                &Value::from("Expected \"%s\", but got \"%s\""),
                expected_type,
                &php::get_debug_type(&[value])?,
            ])?],
        )?);
    }
    Ok(Value::Null)
}
