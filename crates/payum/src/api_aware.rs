//! `ApiAwareTrait`.
//!
//! Upstream: payum/core/Payum/Core/ApiAwareTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn api_aware(class: Class) -> Class {
    class
        .property("protected $api")
        .property("protected $apiClass")
        .method("setApi($api)", set_api)
}

/// `setApi()`.
fn set_api(this: &Value, args: &[Value]) -> Outcome {
    let api = &args[0];
    if !this.get("apiClass")?.is_truthy() {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&php::sprintf(&[&Value::from(
                "You must configure apiClass in __constructor method of the class the trait is \
                 applied to.",
            )])?],
        )?);
    }
    if php::is_string(&[&this.get("apiClass")?])?.is_truthy()
        && !(php::class_exists(&[&this.get("apiClass")?])?.is_truthy()
            || php::interface_exists(&[&this.get("apiClass")?])?.is_truthy())
    {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&php::sprintf(&[
                &Value::from("Api class not found or invalid class. \"%s\", $this->apiClass"),
                &this.get("apiClass")?,
            ])?],
        )?);
    }
    if !api.is_a(&this.get("apiClass")?.text()?) {
        return Err(php::exception(
            r"Payum\Core\Exception\UnsupportedApiException",
            &[&php::sprintf(&[
                &Value::from("Not supported api given. It must be an instance of %s"),
                &if php::is_object(&[&this.get("apiClass")?])?.is_truthy() {
                    php::get_class(&[&this.get("apiClass")?])?
                } else {
                    this.get("apiClass")?
                },
            ])?],
        )?);
    }
    this.set("api", api.clone())?;
    Ok(Value::Null)
}
