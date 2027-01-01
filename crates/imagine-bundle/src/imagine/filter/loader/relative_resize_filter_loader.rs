//! `RelativeResizeFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/RelativeResizeFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\RelativeResizeFilterLoader";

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
    if let Some((method, parameter)) = options.pairs()?.into_iter().next() {
        let filter = construct(
            r"Liip\ImagineBundle\Imagine\Filter\RelativeResize",
            &[&method, &parameter],
        )?;
        return filter.call("apply", &[image]);
    }
    Err(php::exception(
        r"Imagine\Exception\InvalidArgumentException",
        &[&Value::from("Expected method/parameter pair, none given")],
    )?)
}
