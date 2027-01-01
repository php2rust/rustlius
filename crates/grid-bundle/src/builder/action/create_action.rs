//! `CreateAction`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Action/CreateAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Action\CreateAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static create(\
                 array $options = []): \
                 \\Sylius\\Component\\Grid\\Builder\\Action\\ActionInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let action = call_static(
        r"Sylius\Bundle\GridBundle\Builder\Action\Action",
        "create",
        &[&Value::from("create"), &Value::from("create")],
    )?;
    action.call("setLabel", &[&Value::from("sylius.ui.create")])?;
    action.call("setOptions", &[options])?;
    Ok(action)
}
