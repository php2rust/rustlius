//! `BackgroundFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/BackgroundFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\BackgroundFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface"])
        .import(&[
            r"Imagine\Image\ImageInterface",
            r"Imagine\Image\ImagineInterface",
        ])
        .property("protected $imagine")
        .setter("__construct(ImagineInterface $imagine)", "imagine")
        .method("load(ImageInterface $image, array $options = [])", load)
        .register();
}

/// `load()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn load(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    let options = &args[1];
    let x;
    let y;
    let background = image.call("palette", &[])?.call(
        "color",
        &[
            &if options.has_item(&Value::from("color"))? {
                options.item(&Value::from("color"))?
            } else {
                "#fff".into()
            },
            &if options.has_item(&Value::from("transparency"))? {
                options.item(&Value::from("transparency"))?
            } else {
                Value::Null
            },
        ],
    )?;
    let mut top_left = construct(r"Imagine\Image\Point", &[&Value::from(0), &Value::from(0)])?;
    let mut size = image.call("getSize", &[])?;
    if options.has_item(&Value::from("size"))? {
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
        let position = if options.has_item(&Value::from("position"))? {
            options.item(&Value::from("position"))?
        } else {
            "center".into()
        };
        {
            let subject = position.clone();
            if loose(&subject, &Value::from("topleft")) {
                x = Value::from(0);
                y = Value::from(0);
            } else if loose(&subject, &Value::from("top")) {
                x = ops::div(
                    &ops::sub(&width, &image.call("getSize", &[])?.call("getWidth", &[])?)?,
                    &Value::from(2),
                )?;
                y = Value::from(0);
            } else if loose(&subject, &Value::from("topright")) {
                x = ops::sub(&width, &image.call("getSize", &[])?.call("getWidth", &[])?)?;
                y = Value::from(0);
            } else if loose(&subject, &Value::from("left")) {
                x = Value::from(0);
                y = ops::div(
                    &ops::sub(
                        &height,
                        &image.call("getSize", &[])?.call("getHeight", &[])?,
                    )?,
                    &Value::from(2),
                )?;
            } else if loose(&subject, &Value::from("centerright")) {
                x = ops::sub(&width, &image.call("getSize", &[])?.call("getWidth", &[])?)?;
                y = ops::div(
                    &ops::sub(
                        &height,
                        &image.call("getSize", &[])?.call("getHeight", &[])?,
                    )?,
                    &Value::from(2),
                )?;
            } else if loose(&subject, &Value::from("center")) {
                x = ops::div(
                    &ops::sub(&width, &image.call("getSize", &[])?.call("getWidth", &[])?)?,
                    &Value::from(2),
                )?;
                y = ops::div(
                    &ops::sub(
                        &height,
                        &image.call("getSize", &[])?.call("getHeight", &[])?,
                    )?,
                    &Value::from(2),
                )?;
            } else if loose(&subject, &Value::from("centerleft")) {
                x = Value::from(0);
                y = ops::div(
                    &ops::sub(
                        &height,
                        &image.call("getSize", &[])?.call("getHeight", &[])?,
                    )?,
                    &Value::from(2),
                )?;
            } else if loose(&subject, &Value::from("right")) {
                x = ops::sub(&width, &image.call("getSize", &[])?.call("getWidth", &[])?)?;
                y = ops::div(
                    &ops::sub(
                        &height,
                        &image.call("getSize", &[])?.call("getHeight", &[])?,
                    )?,
                    &Value::from(2),
                )?;
            } else if loose(&subject, &Value::from("bottomleft")) {
                x = Value::from(0);
                y = ops::sub(
                    &height,
                    &image.call("getSize", &[])?.call("getHeight", &[])?,
                )?;
            } else if loose(&subject, &Value::from("bottom")) {
                x = ops::div(
                    &ops::sub(&width, &image.call("getSize", &[])?.call("getWidth", &[])?)?,
                    &Value::from(2),
                )?;
                y = ops::sub(
                    &height,
                    &image.call("getSize", &[])?.call("getHeight", &[])?,
                )?;
            } else if loose(&subject, &Value::from("bottomright")) {
                x = ops::sub(&width, &image.call("getSize", &[])?.call("getWidth", &[])?)?;
                y = ops::sub(
                    &height,
                    &image.call("getSize", &[])?.call("getHeight", &[])?,
                )?;
            } else {
                return Err(php::exception(
                    "InvalidArgumentException",
                    &[&php::concat(&[
                        &Value::from("Unexpected position '"),
                        &position,
                        &Value::from("'"),
                    ])?],
                )?);
            }
        }
        size = construct(r"Imagine\Image\Box", &[&width, &height])?;
        top_left = construct(r"Imagine\Image\Point", &[&x, &y])?;
    }
    let canvas = this.get("imagine")?.call("create", &[&size, &background])?;
    canvas.call("paste", &[image, &top_left])
}
