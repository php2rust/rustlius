//! `TaxonImageCreator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Creator/TaxonImageCreator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Creator\TaxonImageCreator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Creator\ImageCreatorInterface"])
        .import(&[
            "SplFileInfo",
            r"Sylius\Component\Core\Model\ImageInterface",
            r"Sylius\Component\Core\Uploader\ImageUploaderInterface",
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $taxonImageFactory")
        .property("private TaxonRepositoryInterface $taxonRepository")
        .property("private ImageUploaderInterface $imageUploader")
        .method(
            "__construct(\
                 FactoryInterface $taxonImageFactory, TaxonRepositoryInterface \
                 $taxonRepository, ImageUploaderInterface $imageUploader)",
            constructor,
        )
        .method(
            "create(\
                 string $ownerIdentifier, ?SplFileInfo $file, ?string $type = null, array \
                 $context = []): ImageInterface",
            create,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("taxonImageFactory", args[0].clone())?;
    this.set("taxonRepository", args[1].clone())?;
    this.set("imageUploader", args[2].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let owner_identifier = &args[0];
    let file = &args[1];
    let type_ = &args[2];
    if file.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\NoFileUploadedException",
            &[],
        )?);
    }
    let owner = this.get("taxonRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => owner_identifier.clone()])],
    )?;
    if owner.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\TaxonNotFoundException",
            &[],
        )?);
    }
    let taxon_image = this.get("taxonImageFactory")?.call("createNew", &[])?;
    taxon_image.call("setFile", &[file])?;
    taxon_image.call("setType", &[type_])?;
    owner.call("addImage", &[&taxon_image])?;
    this.get("imageUploader")?.call("upload", &[&taxon_image])?;
    Ok(taxon_image)
}
