//! `ScaleFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/ScaleFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\ScaleFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface"])
        .import(&[r"Imagine\Image\ImageInterface"])
        .property("protected $dimensionKey")
        .property("protected $ratioKey")
        .property("protected $absoluteRatio")
        .method(
            "__construct($dimensionKey = 'dim', $ratioKey = 'to', $absoluteRatio = true)",
            constructor,
        )
        .method("load(ImageInterface $image, array $options = [])", load)
        .method("protected calcAbsoluteRatio($ratio)", calc_absolute_ratio)
        .method("protected isImageProcessable($ratio)", is_image_processable)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let dimension_key = &args[0];
    let ratio_key = &args[1];
    let absolute_ratio = &args[2];
    this.set("dimensionKey", dimension_key.clone())?;
    this.set("ratioKey", ratio_key.clone())?;
    this.set("absoluteRatio", absolute_ratio.clone())?;
    Ok(Value::Null)
}

/// `load()`.
fn load(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    let options = &args[1];
    if !options.has_item(&this.get("dimensionKey")?)?
        && !options.has_item(&this.get("ratioKey")?)?
    {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::concat(&[
                &Value::from("Missing "),
                &this.get("dimensionKey")?,
                &Value::from(" or "),
                &this.get("ratioKey")?,
                &Value::from(" option."),
            ])?],
        )?);
    }
    let mut size = image.call("getSize", &[])?;
    let orig_width = size.call("getWidth", &[])?;
    let orig_height = size.call("getHeight", &[])?;
    let mut ratio = Value::from(1);
    if options.has_item(&this.get("ratioKey")?)? {
        ratio = if this.get("absoluteRatio")?.is_truthy() {
            options.item(&this.get("ratioKey")?)?
        } else {
            this.call(
                "calcAbsoluteRatio",
                &[&options.item(&this.get("ratioKey")?)?],
            )?
        };
    } else if options.has_item(&this.get("dimensionKey")?)? {
        size = options.item(&this.get("dimensionKey")?)?;
        let width = if size.has_item(&Value::from(0))? {
            size.item(&Value::from(0))?
        } else {
            Value::Null
        };
        let height = if size.has_item(&Value::from(1))? {
            size.item(&Value::from(1))?
        } else {
            Value::Null
        };
        let width_ratio = ops::div(&width, &orig_width)?;
        let height_ratio = ops::div(&height, &orig_height)?;
        if width.is_null() || height.is_null() {
            ratio = php::max(&[&width_ratio, &height_ratio])?;
        } else {
            ratio = if same(&Value::from("min"), &this.get("dimensionKey")?) {
                php::max(&[&width_ratio, &height_ratio])?
            } else {
                php::min(&[&width_ratio, &height_ratio])?
            };
        }
    }
    if this.call("isImageProcessable", &[&ratio])?.is_truthy() {
        let filter = construct(
            r"Imagine\Filter\Basic\Resize",
            &[&construct(
                r"Imagine\Image\Box",
                &[
                    &php::round(&[&ops::mul(&orig_width, &ratio)?])?,
                    &php::round(&[&ops::mul(&orig_height, &ratio)?])?,
                ],
            )?],
        )?;
        return filter.call("apply", &[image]);
    }
    Ok(image.clone())
}

/// `calcAbsoluteRatio()`.
fn calc_absolute_ratio(_: &Value, args: &[Value]) -> Outcome {
    let ratio = &args[0];
    Ok(ratio.clone())
}

/// `isImageProcessable()`.
fn is_image_processable(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}
