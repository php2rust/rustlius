//! `RenderTemplate`.
//!
//! Upstream: payum/core/Payum/Core/Request/RenderTemplate.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\RenderTemplate";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("protected $templateName")
        .property("protected $parameters")
        .property("protected $result")
        .method(
            "__construct($templateName, array $parameters = [])",
            constructor,
        )
        .getter("getTemplateName()", "templateName")
        .getter("getParameters()", "parameters")
        .getter("getResult()", "result")
        .setter("setResult($result)", "result")
        .method("setParameter($name, $value)", set_parameter)
        .method("addParameter($name, $value)", add_parameter)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let template_name = &args[0];
    let parameters = &args[1];
    this.set("templateName", template_name.clone())?;
    this.set("parameters", parameters.clone())?;
    this.set("result", Value::from(""))?;
    Ok(Value::Null)
}

/// `setParameter()`.
fn set_parameter(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.assign_item("parameters", &[Some(name.clone())], value.clone())?;
    Ok(Value::Null)
}

/// `addParameter()`.
fn add_parameter(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    if php::array_key_exists(&[name, &this.get("parameters")?])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Parameter with given name \"%s\" already exists"),
                name,
            ])?],
        )?);
    }
    this.assign_item("parameters", &[Some(name.clone())], value.clone())?;
    Ok(Value::Null)
}
