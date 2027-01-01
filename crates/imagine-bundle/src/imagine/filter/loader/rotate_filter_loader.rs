//! `RotateFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/RotateFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\RotateFilterLoader";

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
    let angle = if options.has_item(&Value::from("angle"))? {
        php::intval(&options.item(&Value::from("angle"))?)
    } else {
        Value::from(0)
    };
    Ok(if same(&Value::from(0), &angle) {
        image.clone()
    } else {
        image.call("rotate", &[&angle])?
    })
}
