//! `FlipFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/FlipFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\FlipFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface"])
        .import(&[r"Imagine\Image\ImageInterface"])
        .method("load(ImageInterface $image, array $options = [])", load)
        .method("private sanitizeOptions(array $options)", sanitize_options)
        .register();
}

/// `load()`.
fn load(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    let mut options = args[1].clone();
    options = this.call("sanitizeOptions", &[&options])?;
    Ok(
        if same(&Value::from("x"), &options.item(&Value::from("axis"))?) {
            image.call("flipHorizontally", &[])?
        } else {
            image.call("flipVertically", &[])?
        },
    )
}

/// `sanitizeOptions()`.
fn sanitize_options(_: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let resolver = construct(r"Symfony\Component\OptionsResolver\OptionsResolver", &[])?;
    resolver.call("setDefault", &[&Value::from("axis"), &Value::from("x")])?;
    resolver.call(
        "setAllowedValues",
        &[
            &Value::from("axis"),
            &Value::from(php_array!["x", "horizontal", "y", "vertical"]),
        ],
    )?;
    resolver.call(
        "setNormalizer",
        &[
            &Value::from("axis"),
            &php::closure(move |args| {
                let value = &args[1];
                Ok(if same(&Value::from("horizontal"), value) {
                    "x".into()
                } else {
                    if same(&Value::from("vertical"), value) {
                        "y".into()
                    } else {
                        value.clone()
                    }
                })
            }),
        ],
    )?;
    match php::attempt(|| resolver.call("resolve", &[options])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\OptionsResolver\Exception\ExceptionInterface"],
            ) =>
        {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\InvalidArgumentException",
                &[&Value::from(
                    "The \"axis\" option must be set to \"x\", \"horizontal\", \"y\", or \
                 \"vertical\".",
                )],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
}
