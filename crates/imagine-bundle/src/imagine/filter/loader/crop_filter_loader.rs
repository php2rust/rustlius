//! `CropFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/CropFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\CropFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface"])
        .import(&[r"Imagine\Image\ImageInterface"])
        .method("load(ImageInterface $image, array $options = [])", load)
        .register();
}

/// `load()`.
fn load(_: &Value, args: &[Value]) -> Outcome {
    let mut image = args[0].clone();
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
    let width = if options
        .item(&Value::from("size"))?
        .has_item(&Value::from(0))?
    {
        options.item(&Value::from("size"))?.item(&Value::from(0))?
    } else {
        Value::Null
    };
    let height = if options
        .item(&Value::from("size"))?
        .has_item(&Value::from(1))?
    {
        options.item(&Value::from("size"))?.item(&Value::from(1))?
    } else {
        Value::Null
    };
    let filter = construct(
        r"Imagine\Filter\Basic\Crop",
        &[
            &construct(r"Imagine\Image\Point", &[&x, &y])?,
            &construct(r"Imagine\Image\Box", &[&width, &height])?,
        ],
    )?;
    image = filter.call("apply", &[&image])?;
    Ok(image)
}
