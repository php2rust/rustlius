//! `DeleteAction`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Action/DeleteAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction";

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
        &[&Value::from("delete"), &Value::from("delete")],
    )?;
    action.call("setLabel", &[&Value::from("sylius.ui.delete")])?;
    action.call("setOptions", &[options])?;
    Ok(action)
}
