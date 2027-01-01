//! `RelativeResize`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/RelativeResize.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\RelativeResize";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Imagine\Filter\FilterInterface"])
        .import(&[r"Imagine\Image\ImageInterface"])
        .property("private $method")
        .property("private $parameter")
        .method("__construct($method, $parameter)", constructor)
        .method("apply(ImageInterface $image): ImageInterface", apply)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let method = &args[0];
    let parameter = &args[1];
    if !php::in_array(&[
        method,
        &Value::from(php_array!["heighten", "increase", "scale", "widen"]),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        return Err(php::exception(
            r"Imagine\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Unsupported method: %s"),
                method,
            ])?],
        )?);
    }
    this.set("method", method.clone())?;
    this.set("parameter", parameter.clone())?;
    Ok(Value::Null)
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    image.call(
        "resize",
        &[&php::call_user_func(&[
            &Value::from(php_array![image.call("getSize", &[])?, this.get("method")?]),
            &this.get("parameter")?,
        ])?],
    )
}
