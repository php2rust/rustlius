//! `PasteFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/PasteFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\PasteFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface"])
        .import(&[
            r"Imagine\Image\ImageInterface",
            r"Imagine\Image\ImagineInterface",
        ])
        .property("protected $imagine")
        .property("protected $projectDir")
        .method(
            "__construct(ImagineInterface $imagine, $projectDir)",
            constructor,
        )
        .method("load(ImageInterface $image, array $options = [])", load)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let imagine = &args[0];
    let project_dir = &args[1];
    this.set("imagine", imagine.clone())?;
    this.set("projectDir", project_dir.clone())?;
    Ok(Value::Null)
}

/// `load()`.
fn load(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    let options = &args[1];
    let x = if options
        .item(&Value::from("start"))?
        .has_item(&Value::from(0))?
    {
        options.item(&Value::from("start"))?.item(&Value::from(0))?
    } else {
        Value::Null
    };
    let y = if options
        .item(&Value::from("start"))?
        .has_item(&Value::from(1))?
    {
        options.item(&Value::from("start"))?.item(&Value::from(1))?
    } else {
        Value::Null
    };
    let image_path = php::strval(&options.item(&Value::from("image"))?)?;
    if call_static(
        r"Liip\ImagineBundle\Imagine\Cache\Helper\PathHelper",
        "containsTraversal",
        &[&image_path],
    )?
    .is_truthy()
    {
        return Err(php::exception(
            r"Liip\ImagineBundle\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "The \"image\" option \"%s\" must not contain \"..\" segments, it has to be \
                 inside the project directory.",
                ),
                &image_path,
            ])?],
        )?);
    }
    let dest_image = this.get("imagine")?.call(
        "open",
        &[&php::concat(&[
            &this.get("projectDir")?,
            &Value::from("/"),
            &image_path,
        ])?],
    )?;
    image.call(
        "paste",
        &[&dest_image, &construct(r"Imagine\Image\Point", &[&x, &y])?],
    )
}
