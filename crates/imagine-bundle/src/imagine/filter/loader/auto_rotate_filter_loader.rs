//! `AutoRotateFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/AutoRotateFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\AutoRotateFilterLoader";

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
    let filter = construct(r"Imagine\Filter\Basic\Autorotate", &[])?;
    filter.call("apply", &[image])
}
