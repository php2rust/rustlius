//! `FixedFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/FixedFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\FixedFilterLoader";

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
    let mut options = args[1].clone();
    let options_resolver = construct(r"Symfony\Component\OptionsResolver\OptionsResolver", &[])?;
    options_resolver.call(
        "setRequired",
        &[&Value::from(php_array!["width", "height"])],
    )?;
    options = options_resolver.call("resolve", &[&options])?;
    let mut size = image.call("getSize", &[])?;
    let box_ = construct(
        r"Imagine\Image\Box",
        &[
            &options.item(&Value::from("width"))?,
            &options.item(&Value::from("height"))?,
        ],
    )?;
    if ops::less(
        &ops::div(&box_.call("getWidth", &[])?, &box_.call("getHeight", &[])?)?,
        &ops::div(&size.call("getWidth", &[])?, &size.call("getHeight", &[])?)?,
    ) {
        size = size.call("heighten", &[&box_.call("getHeight", &[])?])?;
    } else {
        size = size.call("widen", &[&box_.call("getWidth", &[])?])?;
    }
    let resize = construct(r"Imagine\Filter\Basic\Resize", &[&size])?;
    let origin = construct(
        r"Imagine\Image\Point",
        &[
            &php::floor(&[&ops::div(
                &ops::sub(&size.call("getWidth", &[])?, &box_.call("getWidth", &[])?)?,
                &Value::from(2),
            )?])?,
            &php::floor(&[&ops::div(
                &ops::sub(&size.call("getHeight", &[])?, &box_.call("getHeight", &[])?)?,
                &Value::from(2),
            )?])?,
        ],
    )?;
    let crop = construct(r"Imagine\Filter\Basic\Crop", &[&origin, &box_])?;
    image = resize.call("apply", &[&image])?;
    image = crop.call("apply", &[&image])?;
    Ok(image)
}
