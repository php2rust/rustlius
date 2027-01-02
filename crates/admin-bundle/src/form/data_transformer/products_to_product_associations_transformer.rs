//! `ProductsToProductAssociationsTransformer`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/DataTransformer/ProductsToProductAssociationsTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Form\DataTransformer\ProductsToProductAssociationsTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Product\Model\ProductAssociationInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private ?Collection $productAssociations = null")
        .property("private readonly FactoryInterface $productAssociationFactory")
        .property("private readonly RepositoryInterface $productAssociationTypeRepository")
        .method(
            "__construct(\
                 FactoryInterface $productAssociationFactory, RepositoryInterface \
                 $productAssociationTypeRepository)",
            constructor,
        )
        .method("transform(mixed $value): array", transform)
        .method(
            "reverseTransform(mixed $value): ?Collection",
            reverse_transform,
        )
        .method(
            "private getProductAssociationByTypeCode(\
                 string $productAssociationTypeCode): ProductAssociationInterface",
            get_product_association_by_type_code,
        )
        .method(
            "private linkProductsToAssociation(\
                 ProductAssociationInterface $productAssociation, Collection $products): void",
            link_products_to_association,
        )
        .method(
            "private setProductAssociations(?Collection $productAssociations): void",
            set_product_associations,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productAssociationFactory", args[0].clone())?;
    this.set("productAssociationTypeRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    this.call("setProductAssociations", &[value])?;
    if value.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::from(PhpArray::new()));
    }
    let mut values = Value::from(PhpArray::new());
    for (_, product_association) in value.pairs()? {
        php::assign(
            &mut values,
            &[Some(
                product_association
                    .call("getType", &[])?
                    .call("getCode", &[])?,
            )],
            php::clone(&product_association.call("getAssociatedProducts", &[])?)?,
        )?;
    }
    Ok(values)
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !php::is_array(&[value])?.is_truthy() {
        return Ok(Value::Null);
    }
    let product_associations = collection::empty();
    for (product_association_type_code, products) in value.pairs()? {
        if products.call("isEmpty", &[])?.is_truthy() {
            continue;
        }
        let product_association = this.call(
            "getProductAssociationByTypeCode",
            &[&php::strval(&product_association_type_code)?],
        )?;
        this.call(
            "linkProductsToAssociation",
            &[&product_association, &products],
        )?;
        product_associations.call("add", &[&product_association])?;
    }
    this.call("setProductAssociations", &[&Value::Null])?;
    Ok(product_associations)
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

/// `linkProductsToAssociation()`.
fn link_products_to_association(_: &Value, args: &[Value]) -> Outcome {
    let product_association = &args[0];
    let products = &args[1];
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

/// `setProductAssociations()`.
fn set_product_associations(this: &Value, args: &[Value]) -> Outcome {
    let product_associations = &args[0];
    this.set(
        "productAssociations",
        if product_associations.is_a(r"Doctrine\Common\Collections\Collection") {
            product_associations.clone()
        } else {
            collection::empty()
        },
    )?;
    Ok(Value::Null)
}
