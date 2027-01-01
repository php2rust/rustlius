//! `NumericRangeFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Filter/NumericRangeFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Filter\NumericRangeFilter";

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
            "private normalizeAmount(float $amount, int $scale, int $mode): int",
            normalize_amount,
        )
        .method(
            "private getDataValue(array $data, string $key): string",
            get_data_value,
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
    let mut amount;
    if !data.is_truthy() {
        return Ok(Value::Null);
    }
    let field = match options.item(&Value::from("field"))? {
        Value::Null => name.clone(),
        value => value,
    };
    let scale = match options.item(&Value::from("scale"))? {
        Value::Null => Value::from(0),
        value => value,
    };
    let mode = match options.item(&Value::from("rounding_mode"))? {
        Value::Null => Value::from(6),
        value => value,
    };
    let greater_than = this.call("getDataValue", &[data, &Value::from("greaterThan")])?;
    let less_than = this.call("getDataValue", &[data, &Value::from("lessThan")])?;
    let expression_builder = data_source.call("getExpressionBuilder", &[])?;
    if !same(&Value::from(""), &greater_than) {
        inclusive = Value::from(
            (match options.item(&Value::from("inclusive_from"))? {
                Value::Null => Value::from(true),
                value => value,
            })
            .is_truthy(),
        );
        amount = this.call(
            "normalizeAmount",
            &[&php::floatval(&greater_than), &scale, &mode],
        )?;
        if inclusive.is_truthy() {
            data_source.call(
                "restrict",
                &[&expression_builder.call("greaterThanOrEqual", &[&field, &amount])?],
            )?;
        } else {
            data_source.call(
                "restrict",
                &[&expression_builder.call("greaterThan", &[&field, &amount])?],
            )?;
        }
    }
    if !same(&Value::from(""), &less_than) {
        inclusive = Value::from(
            (match options.item(&Value::from("inclusive_to"))? {
                Value::Null => Value::from(true),
                value => value,
            })
            .is_truthy(),
        );
        amount = this.call(
            "normalizeAmount",
            &[&php::floatval(&less_than), &scale, &mode],
        )?;
        if inclusive.is_truthy() {
            data_source.call(
                "restrict",
                &[&expression_builder.call("lessThanOrEqual", &[&field, &amount])?],
            )?;
        } else {
            data_source.call(
                "restrict",
                &[&expression_builder.call("lessThan", &[&field, &amount])?],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `normalizeAmount()`.
fn normalize_amount(_: &Value, args: &[Value]) -> Outcome {
    let amount = &args[0];
    let scale = &args[1];
    let mode = &args[2];
    Ok(php::intval(&php::round(&[
        &ops::mul(amount, &ops::pow(&Value::from(10), scale)?)?,
        mode,
    ])?))
}

/// `getDataValue()`.
fn get_data_value(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let key = &args[1];
    Ok(match data.item(key)? {
        Value::Null => "".into(),
        value => value,
    })
}
