//! `AvatarImageCreator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Creator/AvatarImageCreator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Creator\AvatarImageCreator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Creator\ImageCreatorInterface"])
        .import(&[
            "SplFileInfo",
            r"Sylius\Component\Core\Model\ImageInterface",
            r"Sylius\Component\Core\Uploader\ImageUploaderInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $avatarImageFactory")
        .property("private RepositoryInterface $adminUserRepository")
        .property("private ImageUploaderInterface $imageUploader")
        .method(
            "__construct(\
                 FactoryInterface $avatarImageFactory, RepositoryInterface \
                 $adminUserRepository, ImageUploaderInterface $imageUploader)",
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
    this.set("avatarImageFactory", args[0].clone())?;
    this.set("adminUserRepository", args[1].clone())?;
    this.set("imageUploader", args[2].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let owner_identifier = &args[0];
    let file = &args[1];
    if file.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\NoFileUploadedException",
            &[],
        )?);
    }
    let owner = this
        .get("adminUserRepository")?
        .call("find", &[owner_identifier])?;
    if owner.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\AdminUserNotFoundException",
            &[],
        )?);
    }
    let avatar_image = this.get("avatarImageFactory")?.call("createNew", &[])?;
    avatar_image.call("setFile", &[file])?;
    owner.call("setImage", &[&avatar_image])?;
    this.get("imageUploader")?
        .call("upload", &[&avatar_image])?;
    Ok(avatar_image)
}
