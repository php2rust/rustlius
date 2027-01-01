//! `WatermarkFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/WatermarkFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\WatermarkFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface"])
        .import(&[
            r"Imagine\Image\ImageInterface",
            r"Imagine\Image\ImagineInterface",
        ])
        .property("protected $imagine")
        .property("protected $projectDir")
        .method(
            "__construct(ImagineInterface $imagine, $projectDir)",
            constructor,
        )
        .method("load(ImageInterface $image, array $options = [])", load)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let imagine = &args[0];
    let project_dir = &args[1];
    this.set("imagine", imagine.clone())?;
    this.set("projectDir", project_dir.clone())?;
    Ok(Value::Null)
}

/// `load()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn load(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    let mut options = args[1].clone();
    let x;
    let y;
    options = ops::add(
        &options,
        &Value::from(php_array!["size" => Value::Null, "position" => "center"]),
    )?;
    if same(
        &Value::from("%"),
        &php::mb_substr(&[
            &php::strval(&options.item(&Value::from("size"))?)?,
            &Value::from(-1),
        ])?,
    ) {
        let value = ops::div(
            &php::mb_substr(&[
                &options.item(&Value::from("size"))?,
                &Value::from(0),
                &Value::from(-1),
            ])?,
            &Value::from(100),
        )?;
        php::assign(&mut options, &[Some("size".into())], value)?;
    }
    let image_path = php::strval(&options.item(&Value::from("image"))?)?;
    if call_static(
        r"Liip\ImagineBundle\Imagine\Cache\Helper\PathHelper",
        "containsTraversal",
        &[&image_path],
    )?
    .is_truthy()
    {
        return Err(php::exception(
            r"Liip\ImagineBundle\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "The \"image\" option \"%s\" must not contain \"..\" segments, it has to be \
                 inside the project directory.",
                ),
                &image_path,
            ])?],
        )?);
    }
    let watermark = this.get("imagine")?.call(
        "open",
        &[&php::concat(&[
            &this.get("projectDir")?,
            &Value::from("/"),
            &image_path,
        ])?],
    )?;
    let size = image.call("getSize", &[])?;
    let mut watermark_size = watermark.call("getSize", &[])?;
    if !options.item(&Value::from("size"))?.is_truthy()
        && (ops::less(
            &size.call("getWidth", &[])?,
            &watermark_size.call("getWidth", &[])?,
        ) || ops::less(
            &size.call("getHeight", &[])?,
            &watermark_size.call("getHeight", &[])?,
        ))
    {
        let value = Value::from(1.0);
        php::assign(&mut options, &[Some("size".into())], value)?;
    }
    if options.item(&Value::from("size"))?.is_truthy() {
        let factor = ops::mul(
            &options.item(&Value::from("size"))?,
            &php::min(&[
                &ops::div(
                    &size.call("getWidth", &[])?,
                    &watermark_size.call("getWidth", &[])?,
                )?,
                &ops::div(
                    &size.call("getHeight", &[])?,
                    &watermark_size.call("getHeight", &[])?,
                )?,
            ])?,
        )?;
        watermark.call(
            "resize",
            &[&construct(
                r"Imagine\Image\Box",
                &[
                    &ops::mul(&watermark_size.call("getWidth", &[])?, &factor)?,
                    &ops::mul(&watermark_size.call("getHeight", &[])?, &factor)?,
                ],
            )?],
        )?;
        watermark_size = watermark.call("getSize", &[])?;
    }
    if same(
        &Value::from("multiple"),
        &options.item(&Value::from("position"))?,
    ) {
        let mut paste_x = Value::from(0);
        while ops::less(&paste_x, &size.call("getWidth", &[])?) {
            let mut paste_y = Value::from(0);
            while ops::less(&paste_y, &size.call("getHeight", &[])?) {
                image.call(
                    "paste",
                    &[
                        &watermark,
                        &construct(r"Imagine\Image\Point", &[&paste_x, &paste_y])?,
                    ],
                )?;
                paste_y = ops::add(&paste_y, &watermark_size.call("getHeight", &[])?)?;
            }
            paste_x = ops::add(&paste_x, &watermark_size.call("getWidth", &[])?)?;
        }
        return Ok(image.clone());
    }
    {
        let subject = options.item(&Value::from("position"))?;
        if loose(&subject, &Value::from("topleft")) {
            x = Value::from(0);
            y = Value::from(0);
        } else if loose(&subject, &Value::from("top")) {
            x = ops::div(
                &ops::sub(
                    &size.call("getWidth", &[])?,
                    &watermark_size.call("getWidth", &[])?,
                )?,
                &Value::from(2),
            )?;
            y = Value::from(0);
        } else if loose(&subject, &Value::from("topright")) {
            x = ops::sub(
                &size.call("getWidth", &[])?,
                &watermark_size.call("getWidth", &[])?,
            )?;
            y = Value::from(0);
        } else if loose(&subject, &Value::from("left")) {
            x = Value::from(0);
            y = ops::div(
                &ops::sub(
                    &size.call("getHeight", &[])?,
                    &watermark_size.call("getHeight", &[])?,
                )?,
                &Value::from(2),
            )?;
        } else if loose(&subject, &Value::from("center")) {
            x = ops::div(
                &ops::sub(
                    &size.call("getWidth", &[])?,
                    &watermark_size.call("getWidth", &[])?,
                )?,
                &Value::from(2),
            )?;
            y = ops::div(
                &ops::sub(
                    &size.call("getHeight", &[])?,
                    &watermark_size.call("getHeight", &[])?,
                )?,
                &Value::from(2),
            )?;
        } else if loose(&subject, &Value::from("right")) {
            x = ops::sub(
                &size.call("getWidth", &[])?,
                &watermark_size.call("getWidth", &[])?,
            )?;
            y = ops::div(
                &ops::sub(
                    &size.call("getHeight", &[])?,
                    &watermark_size.call("getHeight", &[])?,
                )?,
                &Value::from(2),
            )?;
        } else if loose(&subject, &Value::from("bottomleft")) {
            x = Value::from(0);
            y = ops::sub(
                &size.call("getHeight", &[])?,
                &watermark_size.call("getHeight", &[])?,
            )?;
        } else if loose(&subject, &Value::from("bottom")) {
            x = ops::div(
                &ops::sub(
                    &size.call("getWidth", &[])?,
                    &watermark_size.call("getWidth", &[])?,
                )?,
                &Value::from(2),
            )?;
            y = ops::sub(
                &size.call("getHeight", &[])?,
                &watermark_size.call("getHeight", &[])?,
            )?;
        } else if loose(&subject, &Value::from("bottomright")) {
            x = ops::sub(
                &size.call("getWidth", &[])?,
                &watermark_size.call("getWidth", &[])?,
            )?;
            y = ops::sub(
                &size.call("getHeight", &[])?,
                &watermark_size.call("getHeight", &[])?,
            )?;
        } else {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::concat(&[
                    &Value::from("Unexpected position '"),
                    &options.item(&Value::from("position"))?,
                    &Value::from("'"),
                ])?],
            )?);
        }
    }
    image.call(
        "paste",
        &[&watermark, &construct(r"Imagine\Image\Point", &[&x, &y])?],
    )
}
