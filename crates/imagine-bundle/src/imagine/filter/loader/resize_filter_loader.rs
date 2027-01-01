//! `ResizeFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/ResizeFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\ResizeFilterLoader";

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
    let image = &args[0];
    let options = &args[1];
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
        r"Imagine\Filter\Basic\Resize",
        &[&construct(r"Imagine\Image\Box", &[&width, &height])?],
    )?;
    filter.call("apply", &[image])
}
