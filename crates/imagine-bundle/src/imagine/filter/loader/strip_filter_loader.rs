//! `StripFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/StripFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\StripFilterLoader";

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
    let filter = construct(r"Imagine\Filter\Basic\Strip", &[])?;
    image = filter.call("apply", &[&image])?;
    Ok(image)
}
