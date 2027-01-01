//! `MoneyFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Filter/MoneyFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Filter\MoneyFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Filtering\FilterInterface"])
        .import(&[r"Sylius\Component\Grid\Data\DataSourceInterface"])
        .method(
            "apply(DataSourceInterface $dataSource, string $name, $data, array $options): void",
            apply,
        )
        .method(
            "private normalizeAmount(float $amount, int $scale): int",
            normalize_amount,
        )
        .register();
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let data_source = &args[0];
    let name = &args[1];
    let data = &args[2];
    let options = &args[3];
    if !data.is_truthy() {
        return Ok(Value::Null);
    }
    let field = match options.item(&Value::from("field"))? {
        Value::Null => name.clone(),
        value => value,
    };
    let scale = php::intval(&match options.item(&Value::from("scale"))? {
        Value::Null => Value::from(2),
        value => value,
    });
    let greater_than = match data.item(&Value::from("greaterThan"))? {
        Value::Null => "".into(),
        value => value,
    };
    let less_than = match data.item(&Value::from("lessThan"))? {
        Value::Null => "".into(),
        value => value,
    };
    let expression_builder = data_source.call("getExpressionBuilder", &[])?;
    if data.item(&Value::from("currency"))?.is_truthy() {
        let currency_field = options.item(&Value::from("currency_field"))?;
        data_source.call(
            "restrict",
            &[&expression_builder.call(
                "equals",
                &[&currency_field, &data.item(&Value::from("currency"))?],
            )?],
        )?;
    }
    if !same(&Value::from(""), &greater_than) {
        data_source.call(
            "restrict",
            &[&expression_builder.call(
                "greaterThan",
                &[
                    &field,
                    &this.call("normalizeAmount", &[&php::floatval(&greater_than), &scale])?,
                ],
            )?],
        )?;
    }
    if !same(&Value::from(""), &less_than) {
        data_source.call(
            "restrict",
            &[&expression_builder.call(
                "lessThan",
                &[
                    &field,
                    &this.call("normalizeAmount", &[&php::floatval(&less_than), &scale])?,
                ],
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `normalizeAmount()`.
fn normalize_amount(_: &Value, args: &[Value]) -> Outcome {
    let amount = &args[0];
    let scale = &args[1];
    Ok(php::intval(&php::round(&[&ops::mul(
        amount,
        &ops::pow(&Value::from(10), scale)?,
    )?])?))
}
