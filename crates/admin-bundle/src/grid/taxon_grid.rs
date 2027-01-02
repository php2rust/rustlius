//! `TaxonGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/TaxonGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\TaxonGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\TaxonGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder
        .call(
            "setRepositoryMethod",
            &[&Value::from("createListQueryBuilder")],
        )?
        .call("setLimits", &[&Value::from(php_array![10, 25, 50])])?
        .call(
            "withFilters",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter",
                    "create",
                    &[&Value::from("code"), &Value::from(php_array!["code"])],
                )?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter",
                    "create",
                    &[
                        &Value::from("name"),
                        &Value::from(php_array!["translation.name"]),
                    ],
                )?,
            ],
        )?;
    Ok(Value::Null)
}
