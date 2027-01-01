//! `ImageUploadListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/ImageUploadListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\ImageUploadListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Uploader\ImageUploaderInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private ImageUploaderInterface $uploader")
        .method("__construct(ImageUploaderInterface $uploader)", constructor)
        .method("uploadImage(GenericEvent $event): void", upload_image)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("uploader", args[0].clone())?;
    Ok(Value::Null)
}

/// `uploadImage()`.
fn upload_image(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let subject = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &subject,
        &Value::from(r"Sylius\Component\Core\Model\ImageAwareInterface"),
    ])?;
    if !subject.call("getImage", &[])?.is_null() {
        this.get("uploader")?
            .call("upload", &[&subject.call("getImage", &[])?])?;
    }
    Ok(Value::Null)
}
