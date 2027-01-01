//! `ThumbnailFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/ThumbnailFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\ThumbnailFilterLoader";

/// `ImageInterface::THUMBNAIL_INSET`.
const INSET: i64 = 1;
/// `ImageInterface::THUMBNAIL_FLAG_UPSCALE`.
const UPSCALE: i64 = 0x0001_0000;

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
    let mut image = args[0].clone();
    let options = &args[1];
    let mut filter = Value::Null;
    let mut mode = Value::from(2);
    if options.item(&Value::from("mode"))?.is_truthy()
        && same(&Value::from("inset"), &options.item(&Value::from("mode"))?)
    {
        mode = Value::from(1);
    }
    if options.item(&Value::from("allow_upscale"))?.is_truthy() {
        mode = Value::from(ops::to_int(&mode) | UPSCALE);
    }
    if options.item(&Value::from("filter"))?.is_truthy() {
        filter = php::constant(&[&php::concat(&[
            &Value::from(r"Imagine\Image\ImageInterface::FILTER_"),
            &php::mb_strtoupper(&[&options.item(&Value::from("filter"))?])?,
        ])?])?;
    }
    if !filter.is_truthy() {
        filter = "undefined".into();
    }
    let mut width = if options
        .item(&Value::from("size"))?
        .has_item(&Value::from(0))?
    {
        options.item(&Value::from("size"))?.item(&Value::from(0))?
    } else {
        Value::Null
    };
    let mut height = if options
        .item(&Value::from("size"))?
        .has_item(&Value::from(1))?
    {
        options.item(&Value::from("size"))?.item(&Value::from(1))?
    } else {
        Value::Null
    };
    let size = image.call("getSize", &[])?;
    let orig_width = size.call("getWidth", &[])?;
    let orig_height = size.call("getHeight", &[])?;
    if width.is_null() || height.is_null() {
        let mut calculated = if height.is_null() {
            ops::mul(&ops::div(&width, &orig_width)?, &orig_height)?
        } else {
            ops::mul(&ops::div(&height, &orig_height)?, &orig_width)?
        };
        if ops::less(&calculated, &Value::from(1)) {
            mode = Value::from(1);
        }
        // The side is rounded up for "inset", so that the configured side stays the smaller one.
        if ops::to_int(&mode) & INSET != 0 {
            calculated = php::ceil(&[&calculated])?;
        }
        calculated = Value::from(ops::to_int(&calculated));
        if width.is_null() {
            width = calculated.clone();
        }
        if height.is_null() {
            height = calculated;
        }
    }
    if ops::less(&width, &orig_width)
        || ops::less(&height, &orig_height)
        || (options.item(&Value::from("allow_upscale"))?.is_truthy()
            && (!same(&orig_width, &width) || !same(&orig_height, &height)))
    {
        filter = construct(
            r"Imagine\Filter\Basic\Thumbnail",
            &[
                &construct(r"Imagine\Image\Box", &[&width, &height])?,
                &mode,
                &filter,
            ],
        )?;
        image = filter.call("apply", &[&image])?;
    }
    Ok(image)
}
