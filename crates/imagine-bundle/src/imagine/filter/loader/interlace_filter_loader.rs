//! `InterlaceFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/InterlaceFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\InterlaceFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface"])
        .import(&[r"Imagine\Image\ImageInterface"])
        .method("load(ImageInterface $image, array $options = [])", load)
        .register();
}

/// `load()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn load(_: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    let options = &args[1];
    let mut mode = "line".into();
    if options.item(&Value::from("mode"))?.is_truthy() {
        mode = options.item(&Value::from("mode"))?;
    }
    image.call("interlace", &[&mode])?;
    Ok(image.clone())
}
