//! `SubItemActionGroup`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/ActionGroup/SubItemActionGroup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\ActionGroup\SubItemActionGroup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Sylius\Component\Grid\Builder\Action\ActionInterface"])
        .method(
            "static create(\
                 ActionInterface ...$actions): \
                 \\Sylius\\Component\\Grid\\Builder\\ActionGroup\\ActionGroupInterface",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let actions = php::rest(args, 0);
    call_static(
        r"Sylius\Component\Grid\Builder\ActionGroup\ActionGroup",
        "create",
        &php::values(&php::array_merge(&[
            &Value::from(php_array!["subitem"]),
            &php::to_array(&actions)?,
        ])?)?
        .iter()
        .collect::<Vec<_>>(),
    )
}
