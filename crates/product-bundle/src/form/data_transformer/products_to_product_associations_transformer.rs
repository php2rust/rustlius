//! `ProductsToProductAssociationsTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/DataTransformer/ProductsToProductAssociationsTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Form\DataTransformer\ProductsToProductAssociationsTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Product\Model\ProductAssociationInterface",
            r"Sylius\Component\Product\Repository\ProductRepositoryInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private ?Collection $productAssociations = null")
        .property("private readonly FactoryInterface $productAssociationFactory")
        .property("private readonly ProductRepositoryInterface $productRepository")
        .property("private readonly RepositoryInterface $productAssociationTypeRepository")
        .method(
            "__construct(\
                 FactoryInterface $productAssociationFactory, ProductRepositoryInterface \
                 $productRepository, RepositoryInterface $productAssociationTypeRepository)",
            constructor,
        )
        .method("transform(mixed $value): mixed", transform)
        .method(
            "reverseTransform(mixed $value): ?Collection",
            reverse_transform,
        )
        .method(
            "private getCodesAsStringFromProducts(Collection $products): ?string",
            get_codes_as_string_from_products,
        )
        .method(
            "private getProductAssociationByTypeCode(\
                 string $productAssociationTypeCode): ProductAssociationInterface",
            get_product_association_by_type_code,
        )
        .method(
            "private setAssociatedProductsByProductCodes(\
                 ProductAssociationInterface $productAssociation, string $productCodes): void",
            set_associated_products_by_product_codes,
        )
        .setter(
            "private setProductAssociations(?Collection $productAssociations): void",
            "productAssociations",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productAssociationFactory", args[0].clone())?;
    this.set("productRepository", args[1].clone())?;
    this.set("productAssociationTypeRepository", args[2].clone())?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    this.call("setProductAssociations", &[value])?;
    if value.is_null() {
        return Ok("".into());
    }
    let mut values = Value::from(PhpArray::new());
    for (_, product_association) in value.pairs()? {
        let product_codes_as_string = this.call(
            "getCodesAsStringFromProducts",
            &[&product_association.call("getAssociatedProducts", &[])?],
        )?;
        php::assign(
            &mut values,
            &[Some(
                product_association
                    .call("getType", &[])?
                    .call("getCode", &[])?,
            )],
            product_codes_as_string.clone(),
        )?;
    }
    Ok(values)
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() || same(&Value::from(""), value) || !php::is_array(&[value])?.is_truthy() {
        return Ok(Value::Null);
    }
    let product_associations = collection::empty();
    for (product_association_type_code, product_codes) in value.pairs()? {
        if product_codes.is_null() {
            continue;
        }
        let product_association = this.call(
            "getProductAssociationByTypeCode",
            &[&php::strval(&product_association_type_code)?],
        )?;
        this.call(
            "setAssociatedProductsByProductCodes",
            &[&product_association, &product_codes],
        )?;
        product_associations.call("add", &[&product_association])?;
    }
    this.call("setProductAssociations", &[&Value::Null])?;
    Ok(product_associations)
}

/// `getCodesAsStringFromProducts()`.
fn get_codes_as_string_from_products(_: &Value, args: &[Value]) -> Outcome {
    let products = &args[0];
    if products.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let mut codes = Value::from(PhpArray::new());
    for (_, product) in products.pairs()? {
        php::assign(&mut codes, &[None], product.call("getCode", &[])?)?;
    }
    php::implode(&[&Value::from(","), &codes])
}

/// `getProductAssociationByTypeCode()`.
fn get_product_association_by_type_code(this: &Value, args: &[Value]) -> Outcome {
    let product_association_type_code = &args[0];
    for (_, product_association) in this.get("productAssociations")?.pairs()? {
        if same(
            product_association_type_code,
            &product_association
                .call("getType", &[])?
                .call("getCode", &[])?,
        ) {
            return Ok(product_association);
        }
    }
    let product_association_type = this.get("productAssociationTypeRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => product_association_type_code.clone()],
        )],
    )?;
    let product_association = this
        .get("productAssociationFactory")?
        .call("createNew", &[])?;
    product_association.call("setType", &[&product_association_type])?;
    Ok(product_association)
}

/// `setAssociatedProductsByProductCodes()`.
fn set_associated_products_by_product_codes(this: &Value, args: &[Value]) -> Outcome {
    let product_association = &args[0];
    let product_codes = &args[1];
    let products = this.get("productRepository")?.call(
        "findBy",
        &[&Value::from(
            php_array!["code" => php::explode(&[&Value::from(","), product_codes])?],
        )],
    )?;
    product_association.call("clearAssociatedProducts", &[])?;
    for (_, product) in products.pairs()? {
        assert::is_instance_of(&[
            &product,
            &Value::from(r"Sylius\Component\Product\Model\ProductInterface"),
        ])?;
        product_association.call("addAssociatedProduct", &[&product])?;
    }
    Ok(Value::Null)
}
