//! `TaxCategoryGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/TaxCategoryGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\TaxCategoryGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\TaxCategoryGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder
        .call("setLimits", &[&Value::from(php_array![10, 25, 50])])?
        .call(
            "addOrderBy",
            &[&Value::from("nameAndDescription"), &Value::from("asc")],
        )?
        .call(
            "withFields",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\TwigField",
                    "create",
                    &[
                        &Value::from("nameAndDescription"),
                        &Value::from("@SyliusUi/grid/field/name_and_description.html.twig"),
                    ],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.name")])?
                .call("setPath", &[&Value::from(".")])?
                .call("setSortable", &[&Value::from(true), &Value::from("name")])?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\TwigField",
                    "create",
                    &[
                        &Value::from("code"),
                        &Value::from("@SyliusAdmin/shared/grid/field/code.html.twig"),
                    ],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.code")])?
                .call("setSortable", &[&Value::from(true)])?,
            ],
        )?
        .call(
            "withFilters",
            &[&call_static(
                r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter",
                "create",
                &[
                    &Value::from("search"),
                    &Value::from(php_array!["code", "name"]),
                ],
            )?
            .call("setLabel", &[&Value::from("sylius.ui.search")])?
            .call(
                "addFormOption",
                &[&Value::from("type"), &Value::from("contains")],
            )?],
        )?
        .call(
            "withMainActions",
            &[&call_static(
                r"Sylius\Bundle\GridBundle\Builder\Action\CreateAction",
                "create",
                &[],
            )?],
        )?
        .call(
            "withItemActions",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction",
                    "create",
                    &[],
                )?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction",
                    "create",
                    &[],
                )?,
            ],
        )?
        .call(
            "withBulkActions",
            &[&call_static(
                r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction",
                "create",
                &[],
            )?],
        )?;
    Ok(Value::Null)
}
