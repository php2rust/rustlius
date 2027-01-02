//! `ExchangeRateGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ExchangeRateGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ExchangeRateGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ExchangeRateGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $currencyClass")
        .method("__construct(string $currencyClass)", constructor)
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("currencyClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder
        .call("setLimits", &[&Value::from(php_array![10, 25, 50])])?
        .call("addOrderBy", &[&Value::from("id"), &Value::from("desc")])?
        .call(
            "withFields",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\StringField",
                    "create",
                    &[&Value::from("id")],
                )?
                .call("setEnabled", &[&Value::from(false)])?
                .call("setSortable", &[&Value::from(true)])?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\StringField",
                    "create",
                    &[&Value::from("sourceCurrency")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.source_currency")])?
                .call("setPath", &[&Value::from("sourceCurrency.name")])?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\StringField",
                    "create",
                    &[&Value::from("targetCurrency")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.target_currency")])?
                .call("setPath", &[&Value::from("targetCurrency.name")])?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\StringField",
                    "create",
                    &[&Value::from("ratio")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.ratio")])?
                .call("setPath", &[&Value::from("ratio")])?
                .call("setSortable", &[&Value::from(true)])?,
            ],
        )?
        .call(
            "withFilters",
            &[&call_static(
                r"Sylius\Bundle\GridBundle\Builder\Filter\EntityFilter",
                "create",
                &[
                    &Value::from("currency"),
                    &this.get("currencyClass")?,
                    &Value::Null,
                    &Value::from(php_array!["sourceCurrency", "targetCurrency"]),
                ],
            )?
            .call("setLabel", &[&Value::from("sylius.ui.currency")])?
            .call(
                "addFormOption",
                &[&Value::from("choice_label"), &Value::from("name")],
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
