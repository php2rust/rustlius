//! `BulkActionGridExtension`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Twig/BulkActionGridExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Twig\BulkActionGridExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Bundle\GridBundle\Templating\Helper\BulkActionGridHelper"])
        .property("private BulkActionGridHelper $bulkActionGridHelper")
        .setter(
            "__construct(BulkActionGridHelper $bulkActionGridHelper)",
            "bulkActionGridHelper",
        )
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_grid_render_bulk_action"),
            &Value::from(php_array![
                this.get("bulkActionGridHelper")?,
                "renderBulkAction"
            ]),
            &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
        ]
    )?]))
}
