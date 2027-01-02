//! `Parameters`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Controller/Parameters.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\Parameters";

const PARENT: &str = r"Symfony\Component\HttpFoundation\ParameterBag";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(PARENT)
        .method("get(string $key, $default = null): mixed", get)
        .register();
}

/// `get()`: the default takes the place of a parameter that is `null`, too.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let [key, default] = [&args[0], &args[1]];
    let result = this.call_of(PARENT, "get", &[key, default])?;
    if result.is_null() && !default.is_null() && this.call("has", &[key])?.is_truthy() {
        return Ok(default.clone());
    }
    Ok(result)
}
