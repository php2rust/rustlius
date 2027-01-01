//! `ResourceAutocompleteFilter`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Grid/Filter/ResourceAutocompleteFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Grid\Filter\ResourceAutocompleteFilter";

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
    let expression_builder = data_source.call("getExpressionBuilder", &[])?;
    let fields = match options.item(&Value::from("fields"))? {
        Value::Null => Value::from(php_array![name.clone()]),
        value => value,
    };
    assert::string(&[data])?;
    let values = php::explode(&[&Value::from(","), data])?;
    let mut expressions = Value::from(PhpArray::new());
    for (_, field) in fields.pairs()? {
        for (_, value) in values.pairs()? {
            php::assign(
                &mut expressions,
                &[None],
                expression_builder.call("equals", &[&field, &value])?,
            )?;
        }
    }
    data_source.call(
        "restrict",
        &[&expression_builder.call(
            "orX",
            &php::values(&expressions)?.iter().collect::<Vec<_>>(),
        )?],
    )?;
    Ok(Value::Null)
}
