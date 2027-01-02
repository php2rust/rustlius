//! `TaxRateGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/TaxRateGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\TaxRateGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\TaxRateGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder
        .call("setLimits", &[&Value::from(php_array![10, 25, 50])])?
        .call("addOrderBy", &[&Value::from("name"), &Value::from("asc")])?
        .call(
            "withFields",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\TwigField",
                    "create",
                    &[
                        &Value::from("name"),
                        &Value::from("@SyliusAdmin/shared/grid/field/name.html.twig"),
                    ],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.name")])?
                .call("setSortable", &[&Value::from(true)])?,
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
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\StringField",
                    "create",
                    &[&Value::from("zone")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.zone")])?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\StringField",
                    "create",
                    &[&Value::from("category")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.category")])?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\TwigField",
                    "create",
                    &[
                        &Value::from("amount"),
                        &Value::from("@SyliusUi/grid/field/percent.html.twig"),
                    ],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.amount")])?
                .call("setSortable", &[&Value::from(true)])?,
            ],
        )?
        .call(
            "withFilters",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
                    "create",
                    &[&Value::from("startDate"), &Value::from("date")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.start_date")])?
                .call(
                    "setOptions",
                    &[&Value::from(php_array!["inclusive_to" => true])],
                )?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Filter\DateFilter",
                    "create",
                    &[&Value::from("endDate")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.end_date")])?
                .call(
                    "setOptions",
                    &[&Value::from(php_array!["inclusive_to" => true])],
                )?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter",
                    "create",
                    &[
                        &Value::from("search"),
                        &Value::from(php_array!["code", "name"]),
                    ],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.search")])?,
            ],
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
