//! `ProductImageCreator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Creator/ProductImageCreator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Creator\ProductImageCreator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Creator\ImageCreatorInterface"])
        .import(&[
            r"ApiPlatform\Metadata\IriConverterInterface",
            "SplFileInfo",
            r"Sylius\Component\Core\Model\ImageInterface",
            r"Sylius\Component\Core\Model\ProductImageInterface",
            r"Sylius\Component\Core\Repository\ProductRepositoryInterface",
            r"Sylius\Component\Core\Uploader\ImageUploaderInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $productImageFactory")
        .property("private ProductRepositoryInterface $productRepository")
        .property("private ImageUploaderInterface $imageUploader")
        .property("private IriConverterInterface $iriConverter")
        .method(
            "__construct(\
                 FactoryInterface $productImageFactory, ProductRepositoryInterface \
                 $productRepository, ImageUploaderInterface $imageUploader, \
                 IriConverterInterface $iriConverter)",
            constructor,
        )
        .method(
            "create(\
                 string $ownerIdentifier, ?SplFileInfo $file, ?string $type = null, array \
                 $context = []): ImageInterface",
            create,
        )
        .method(
            "private setProductVariants(\
                 ProductImageInterface $productImage, array $productVariantsIris): void",
            set_product_variants,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productImageFactory", args[0].clone())?;
    this.set("productRepository", args[1].clone())?;
    this.set("imageUploader", args[2].clone())?;
    this.set("iriConverter", args[3].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let owner_identifier = &args[0];
    let file = &args[1];
    let type_ = &args[2];
    let context = &args[3];
    if file.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\NoFileUploadedException",
            &[],
        )?);
    }
    let owner = this.get("productRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => owner_identifier.clone()])],
    )?;
    if owner.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\ProductNotFoundException",
            &[],
        )?);
    }
    let product_image = this.get("productImageFactory")?.call("createNew", &[])?;
    product_image.call("setFile", &[file])?;
    product_image.call("setType", &[type_])?;
    if context.item(&Value::from("productVariants"))?.is_truthy() {
        this.call(
            "setProductVariants",
            &[
                &product_image,
                &context.item(&Value::from("productVariants"))?,
            ],
        )?;
    }
    owner.call("addImage", &[&product_image])?;
    this.get("imageUploader")?
        .call("upload", &[&product_image])?;
    Ok(product_image)
}

/// `setProductVariants()`.
fn set_product_variants(this: &Value, args: &[Value]) -> Outcome {
    let product_image = &args[0];
    let product_variants_iris = &args[1];
    for (_, product_variant_iri) in product_variants_iris.pairs()? {
        let product_variant = this
            .get("iriConverter")?
            .call("getResourceFromIri", &[&product_variant_iri])?;
        assert::is_instance_of(&[
            &product_variant,
            &Value::from(r"Sylius\Component\Core\Model\ProductVariantInterface"),
        ])?;
        product_image.call("addProductVariant", &[&product_variant])?;
    }
    Ok(Value::Null)
}
