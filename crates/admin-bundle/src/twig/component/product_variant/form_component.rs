//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/ProductVariant/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\ProductVariant\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Repository\ProductRepositoryInterface",
            r"Sylius\Component\Product\Factory\ProductVariantFactoryInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
        ])
        .property("ProductInterface $product")
        .property("protected readonly ProductVariantFactoryInterface $productVariantFactory")
        .property("protected readonly ProductRepositoryInterface $productRepository")
        .method(
            "__construct(\
                 RepositoryInterface $productVariantRepository, FormFactoryInterface \
                 $formFactory, string $resourceClass, string $formClass, \
                 ProductVariantFactoryInterface $productVariantFactory, \
                 ProductRepositoryInterface $productRepository)",
            constructor,
        )
        .method(
            "hydrateProduct(mixed $value): ?ProductInterface",
            hydrate_product,
        )
        .method(
            "dehydrateProduct(ProductInterface $product): mixed",
            dehydrate_product,
        )
        .method(
            "protected createResource(): ResourceInterface",
            create_resource,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "$product",
            "LiveProp",
            &[
                ("hydrateWith", "hydrateProduct".into()),
                ("dehydrateWith", "dehydrateProduct".into()),
                ("fieldName", "product".into()),
            ],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantFactory", args[4].clone())?;
    this.set("productRepository", args[5].clone())?;
    let product_variant_repository = &args[0];
    let form_factory = &args[1];
    let resource_class = &args[2];
    let form_class = &args[3];
    this.call(
        "initialize",
        &[
            product_variant_repository,
            form_factory,
            resource_class,
            form_class,
        ],
    )?;
    Ok(Value::Null)
}

/// `hydrateProduct()`.
fn hydrate_product(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    this.get("productRepository")?.call("find", &[value])
}

/// `dehydrateProduct()`.
fn dehydrate_product(_: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    product.call("getId", &[])
}

/// `createResource()`.
fn create_resource(this: &Value, _: &[Value]) -> Outcome {
    this.get("productVariantFactory")?
        .call("createForProduct", &[&this.get("product")?])
}
