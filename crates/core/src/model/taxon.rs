//! `Taxon`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Taxon.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Taxon";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Taxonomy\Model\Taxon")
        .implements(&[
            r"Sylius\Component\Core\Model\TaxonInterface",
            r"Doctrine\Common\Comparable",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Component\Core\Model\ImagesAwareInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $images")
        .method("__construct()", constructor)
        .getter("getImages(): Collection", "images")
        .method(
            "getImagesByType(string $type): Collection",
            get_images_by_type,
        )
        .not_empty("hasImages(): bool", "images")
        .contains("hasImage(ImageInterface $image): bool", "images")
        .method("addImage(ImageInterface $image): void", add_image)
        .method("removeImage(ImageInterface $image): void", remove_image)
        .method(
            "static getTranslationClass(): string",
            get_translation_class,
        )
        .method("compareTo($other): int", compare_to)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(r"Sylius\Component\Taxonomy\Model\Taxon", "__construct", &[])?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    this.set("images", collection::empty())?;
    Ok(Value::Null)
}

/// `getImagesByType()`.
fn get_images_by_type(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    this.get("images")?.call(
        "filter",
        &[&{
            let type_ = type_.clone();
            php::closure(move |args| {
                let image = &args[0];
                Ok(Value::from(same(&type_, &image.call("getType", &[])?)))
            })
        }],
    )
}

/// `addImage()`.
fn add_image(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    image.call("setOwner", &[this])?;
    this.get("images")?.call("add", &[image])?;
    Ok(Value::Null)
}

/// `removeImage()`.
fn remove_image(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    if this.call("hasImage", &[image])?.is_truthy() {
        image.call("setOwner", &[&Value::Null])?;
        this.get("images")?.call("removeElement", &[image])?;
    }
    Ok(Value::Null)
}

/// `getTranslationClass()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn get_translation_class(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Component\Taxonomy\Model\TaxonTranslation".into())
}

/// `compareTo()`.
fn compare_to(this: &Value, args: &[Value]) -> Outcome {
    let other = &args[0];
    Ok(if same(&this.get("code")?, &other.call("getCode", &[])?) {
        Value::from(0)
    } else {
        Value::from(1)
    })
}
