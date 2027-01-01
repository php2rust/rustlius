//! `SelectFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Filter/SelectFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Filter\SelectFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Filtering\FilterInterface"])
        .import(&[r"Sylius\Component\Grid\Data\DataSourceInterface"])
        .method(
            "apply(DataSourceInterface $dataSource, string $name, $data, array $options): void",
            apply,
        )
        .register();
}

/// `apply()`.
fn apply(_: &Value, args: &[Value]) -> Outcome {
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
    if php::is_array(&[data])?.is_truthy() {
        data_source.call(
            "restrict",
            &[&data_source
                .call("getExpressionBuilder", &[])?
                .call("in", &[&field, data])?],
        )?;
        return Ok(Value::Null);
    }
    data_source.call(
        "restrict",
        &[&data_source
            .call("getExpressionBuilder", &[])?
            .call("equals", &[&field, data])?],
    )?;
    Ok(Value::Null)
}
