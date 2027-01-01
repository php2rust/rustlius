//! `ImagesRemoveListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/ImagesRemoveListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\ImagesRemoveListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\Event\OnFlushEventArgs",
            r"Doctrine\ORM\Event\PostFlushEventArgs",
            r"Liip\ImagineBundle\Imagine\Cache\CacheManager",
            r"Liip\ImagineBundle\Imagine\Filter\FilterManager",
            r"Sylius\Component\Core\Uploader\ImageUploaderInterface",
        ])
        .property("private array $imagesToDelete = []")
        .property("private ImageUploaderInterface $imageUploader")
        .property("private CacheManager $cacheManager")
        .property("private FilterManager $filterManager")
        .method(
            "__construct(\
                 ImageUploaderInterface $imageUploader, CacheManager $cacheManager, \
                 FilterManager $filterManager)",
            constructor,
        )
        .method("onFlush(OnFlushEventArgs $event): void", on_flush)
        .method("postFlush(PostFlushEventArgs $event): void", post_flush)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("imageUploader", args[0].clone())?;
    this.set("cacheManager", args[1].clone())?;
    this.set("filterManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `onFlush()`.
fn on_flush(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    for (_, entity_deletion) in event
        .call("getObjectManager", &[])?
        .call("getUnitOfWork", &[])?
        .call("getScheduledEntityDeletions", &[])?
        .pairs()?
    {
        if !entity_deletion.is_a(r"Sylius\Component\Core\Model\ImageInterface") {
            continue;
        }
        let path = entity_deletion.call("getPath", &[])?;
        if path.is_null() {
            continue;
        }
        if !php::in_array(&[&path, &this.get("imagesToDelete")?, &Value::from(true)])?.is_truthy() {
            this.assign_item("imagesToDelete", &[None], path.clone())?;
        }
    }
    Ok(Value::Null)
}

/// `postFlush()`.
fn post_flush(this: &Value, _: &[Value]) -> Outcome {
    for (key, image_path) in this.get("imagesToDelete")?.pairs()? {
        this.get("imageUploader")?.call("remove", &[&image_path])?;
        this.get("cacheManager")?.call(
            "remove",
            &[
                &image_path,
                &php::array_keys(&[&this
                    .get("filterManager")?
                    .call("getFilterConfiguration", &[])?
                    .call("all", &[])?])?,
            ],
        )?;
        this.unset_item("imagesToDelete", &key)?;
    }
    Ok(Value::Null)
}
