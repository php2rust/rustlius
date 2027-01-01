//! `ApplyTransitionAction`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Action/ApplyTransitionAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Action\ApplyTransitionAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 string $name, string $route, array $routeParameters = [], array $options = \
                 []): \\Sylius\\Component\\Grid\\Builder\\Action\\ActionInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let route = &args[1];
    let route_parameters = &args[2];
    let mut options = args[3].clone();
    let action = call_static(
        r"Sylius\Bundle\GridBundle\Builder\Action\Action",
        "create",
        &[name, &Value::from("apply_transition")],
    )?;
    options = php::array_merge(&[
        &Value::from(
            php_array!["link" => Value::from(php_array!["route" => route.clone(), "parameters" => route_parameters.clone()]), "transition" => name.clone()],
        ),
        &options,
    ])?;
    action.call("setOptions", &[&options])?;
    Ok(action)
}
