//! `ImageUploader`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Uploader/ImageUploader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Uploader\ImageUploader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Uploader\ImageUploaderInterface"])
        .import(&[
            r"Sylius\Component\Core\Filesystem\Adapter\FilesystemAdapterInterface",
            r"Sylius\Component\Core\Generator\ImagePathGeneratorInterface",
            r"Sylius\Component\Core\Model\ImageInterface",
        ])
        .property("protected readonly FilesystemAdapterInterface $filesystem")
        .property("protected readonly ImagePathGeneratorInterface $imagePathGenerator")
        .method(
            "__construct(\
                 FilesystemAdapterInterface $filesystem, ImagePathGeneratorInterface \
                 $imagePathGenerator)",
            constructor,
        )
        .method("upload(ImageInterface $image): void", upload)
        .method("remove(string $path): bool", remove)
        .method(
            "private isAdBlockingProne(string $path): bool",
            is_ad_blocking_prone,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("filesystem", args[0].clone())?;
    this.set("imagePathGenerator", args[1].clone())?;
    Ok(Value::Null)
}

/// `upload()`.
fn upload(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    let mut path;
    if !image.call("hasFile", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let file = image.call("getFile", &[])?;
    assert::is_instance_of(&[
        &file,
        &Value::from(r"Symfony\Component\HttpFoundation\File\File"),
    ])?;
    if !image.call("getPath", &[])?.is_null()
        && this
            .get("filesystem")?
            .call("has", &[&image.call("getPath", &[])?])?
            .is_truthy()
    {
        this.call("remove", &[&image.call("getPath", &[])?])?;
    }
    loop {
        path = this.get("imagePathGenerator")?.call("generate", &[image])?;

        if !(this.call("isAdBlockingProne", &[&path])?.is_truthy()
            || this.get("filesystem")?.call("has", &[&path])?.is_truthy())
        {
            break;
        }
    }
    image.call("setPath", &[&path])?;
    this.get("filesystem")?.call(
        "write",
        &[
            &image.call("getPath", &[])?,
            &php::file_get_contents(&[&file.call("getPathname", &[])?])?,
        ],
    )?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    match php::attempt(|| {
        this.get("filesystem")?.call("delete", &[path])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Core\Filesystem\Exception\FileNotFoundException"],
            ) =>
        {
            return Ok(Value::from(false));
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::from(true))
}

/// `isAdBlockingProne()`.
fn is_ad_blocking_prone(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    php::str_contains(&[path, &Value::from("ad")])
}
