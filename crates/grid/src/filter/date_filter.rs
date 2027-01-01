//! `DateFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Filter/DateFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Filter\DateFilter";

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
            "private getDateTime(array $data, string $defaultTime): ?string",
            get_date_time,
        )
        .register();
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let data_source = &args[0];
    let name = &args[1];
    let data = &args[2];
    let options = &args[3];
    let mut inclusive;
    let expression_builder = data_source.call("getExpressionBuilder", &[])?;
    let field = match options.item(&Value::from("field"))? {
        Value::Null => name.clone(),
        value => value,
    };
    let from = if data.has_item(&Value::from("from"))? {
        this.call(
            "getDateTime",
            &[&data.item(&Value::from("from"))?, &Value::from("00:00")],
        )?
    } else {
        Value::Null
    };
    if !from.is_null() {
        inclusive = match options.item(&Value::from("inclusive_from"))? {
            Value::Null => Value::from(true),
            value => value,
        };
        if same(&Value::from(true), &inclusive) {
            data_source.call(
                "restrict",
                &[&expression_builder.call("greaterThanOrEqual", &[&field, &from])?],
            )?;
        } else {
            data_source.call(
                "restrict",
                &[&expression_builder.call("greaterThan", &[&field, &from])?],
            )?;
        }
    }
    let to = if data.has_item(&Value::from("to"))? {
        this.call(
            "getDateTime",
            &[&data.item(&Value::from("to"))?, &Value::from("23:59")],
        )?
    } else {
        Value::Null
    };
    if !to.is_null() {
        inclusive = match options.item(&Value::from("inclusive_to"))? {
            Value::Null => Value::from(false),
            value => value,
        };
        if same(&Value::from(true), &inclusive) {
            data_source.call(
                "restrict",
                &[&expression_builder.call("lessThanOrEqual", &[&field, &to])?],
            )?;
        } else {
            data_source.call(
                "restrict",
                &[&expression_builder.call("lessThan", &[&field, &to])?],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `getDateTime()`.
fn get_date_time(_: &Value, args: &[Value]) -> Outcome {
    let mut data = args[0].clone();
    let default_time = &args[1];
    if !data.item(&Value::from("date"))?.is_truthy() {
        return Ok(Value::Null);
    }
    if !data.item(&Value::from("time"))?.is_truthy() {
        php::assign(&mut data, &[Some("time".into())], default_time.clone())?;
    }
    php::concat(&[
        &data.item(&Value::from("date"))?,
        &Value::from(" "),
        &data.item(&Value::from("time"))?,
    ])
}
