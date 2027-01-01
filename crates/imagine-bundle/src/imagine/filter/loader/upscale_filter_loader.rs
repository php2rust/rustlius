//! `UpscaleFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/UpscaleFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\UpscaleFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Liip\ImagineBundle\Imagine\Filter\Loader\ScaleFilterLoader")
        .method("__construct()", constructor)
        .method("protected calcAbsoluteRatio($ratio)", calc_absolute_ratio)
        .method("protected isImageProcessable($ratio)", is_image_processable)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Liip\ImagineBundle\Imagine\Filter\Loader\ScaleFilterLoader",
        "__construct",
        &[&Value::from("min"), &Value::from("by"), &Value::from(false)],
    )?;
    Ok(Value::Null)
}

/// `calcAbsoluteRatio()`.
fn calc_absolute_ratio(_: &Value, args: &[Value]) -> Outcome {
    let ratio = &args[0];
    ops::add(&Value::from(1), ratio)
}

/// `isImageProcessable()`.
fn is_image_processable(_: &Value, args: &[Value]) -> Outcome {
    let ratio = &args[0];
    Ok(Value::from(ops::less(&Value::from(1), ratio)))
}
