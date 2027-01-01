//! `ImagesUploadListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/ImagesUploadListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\ImagesUploadListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Model\ImagesAwareInterface",
            r"Sylius\Component\Core\Uploader\ImageUploaderInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private ImageUploaderInterface $uploader")
        .method("__construct(ImageUploaderInterface $uploader)", constructor)
        .method("uploadImages(GenericEvent $event): void", upload_images)
        .method(
            "private uploadSubjectImages(ImagesAwareInterface $subject): void",
            upload_subject_images,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("uploader", args[0].clone())?;
    Ok(Value::Null)
}

/// `uploadImages()`.
fn upload_images(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let subject = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &subject,
        &Value::from(r"Sylius\Component\Core\Model\ImagesAwareInterface"),
    ])?;
    this.call("uploadSubjectImages", &[&subject])?;
    Ok(Value::Null)
}

/// `uploadSubjectImages()`.
fn upload_subject_images(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let images = subject.call("getImages", &[])?;
    for (_, image) in images.pairs()? {
        if image.call("hasFile", &[])?.is_truthy() {
            this.get("uploader")?.call("upload", &[&image])?;
        }
        if image.call("getPath", &[])?.is_null() {
            images.call("removeElement", &[&image])?;
        }
    }
    Ok(Value::Null)
}
