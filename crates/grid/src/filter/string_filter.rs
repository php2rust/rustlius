//! `StringFilter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Filter/StringFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Filter\StringFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Filtering\FilterInterface"])
        .import(&[
            r"Sylius\Component\Grid\Data\DataSourceInterface",
            r"Sylius\Component\Grid\Data\ExpressionBuilderInterface",
            r"Sylius\Component\Grid\Data\MemberOfAwareExpressionBuilderInterface",
        ])
        .method(
            "apply(DataSourceInterface $dataSource, string $name, $data, array $options): void",
            apply,
        )
        .method(
            "private getExpression(\
                 ExpressionBuilderInterface|MemberOfAwareExpressionBuilderInterface \
                 $expressionBuilder, string $type, string $field, $value)",
            get_expression,
        )
        .register();
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let data_source = &args[0];
    let name = &args[1];
    let data = &args[2];
    let options = &args[3];
    let expression_builder = data_source.call("getExpressionBuilder", &[])?;
    let value = if php::is_array(&[data])?.is_truthy() {
        data.item(&Value::from("value"))?
    } else {
        data.clone()
    };
    let type_ = match data.item(&Value::from("type"))? {
        Value::Null => match options.item(&Value::from("type"))? {
            Value::Null => "contains".into(),
            value => value,
        },
        value => value,
    };
    let fields = match options.item(&Value::from("fields"))? {
        Value::Null => Value::from(php_array![name.clone()]),
        value => value,
    };
    if !php::in_array(&[
        &type_,
        &Value::from(php_array!["not_empty", "empty"]),
        &Value::from(true),
    ])?
    .is_truthy()
        && same(&Value::from(""), &php::trim(&[&php::strval(&value)?])?)
    {
        return Ok(Value::Null);
    }
    if same(&Value::from(1), &php::count(&[&fields])?) {
        data_source.call(
            "restrict",
            &[&this.call(
                "getExpression",
                &[
                    &expression_builder,
                    &type_,
                    &php::current(&[&fields])?,
                    &value,
                ],
            )?],
        )?;
        return Ok(Value::Null);
    }
    let mut expressions = Value::from(PhpArray::new());
    for (_, field) in fields.pairs()? {
        php::assign(
            &mut expressions,
            &[None],
            this.call(
                "getExpression",
                &[&expression_builder, &type_, &field, &value],
            )?,
        )?;
    }
    if same(&Value::from("not_equal"), &type_) {
        data_source.call(
            "restrict",
            &[&expression_builder.call(
                "andX",
                &php::values(&expressions)?.iter().collect::<Vec<_>>(),
            )?],
        )?;
        return Ok(Value::Null);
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

/// `getExpression()`.
fn get_expression(_: &Value, args: &[Value]) -> Outcome {
    let expression_builder = &args[0];
    let type_ = &args[1];
    let field = &args[2];
    let value = &args[3];
    {
        let subject = type_.clone();
        if loose(&subject, &Value::from("equal")) {
            return expression_builder.call("equals", &[field, value]);
        } else if loose(&subject, &Value::from("not_equal")) {
            return expression_builder.call("notEquals", &[field, value]);
        } else if loose(&subject, &Value::from("empty")) {
            return expression_builder.call("isNull", &[field]);
        } else if loose(&subject, &Value::from("not_empty")) {
            return expression_builder.call("isNotNull", &[field]);
        } else if loose(&subject, &Value::from("contains")) {
            return expression_builder.call(
                "like",
                &[
                    field,
                    &php::concat(&[&Value::from("%"), value, &Value::from("%")])?,
                ],
            );
        } else if loose(&subject, &Value::from("not_contains")) {
            return expression_builder.call(
                "notLike",
                &[
                    field,
                    &php::concat(&[&Value::from("%"), value, &Value::from("%")])?,
                ],
            );
        } else if loose(&subject, &Value::from("starts_with")) {
            return expression_builder
                .call("like", &[field, &php::concat(&[value, &Value::from("%")])?]);
        } else if loose(&subject, &Value::from("ends_with")) {
            return expression_builder
                .call("like", &[field, &php::concat(&[&Value::from("%"), value])?]);
        } else if loose(&subject, &Value::from("in")) {
            return expression_builder.call(
                "in",
                &[
                    field,
                    &php::array_map(&[
                        &Value::from("trim"),
                        &php::explode(&[&Value::from(","), &php::strval(value)?])?,
                    ])?,
                ],
            );
        } else if loose(&subject, &Value::from("not_in")) {
            return expression_builder.call(
                "notIn",
                &[
                    field,
                    &php::array_map(&[
                        &Value::from("trim"),
                        &php::explode(&[&Value::from(","), &php::strval(value)?])?,
                    ])?,
                ],
            );
        } else if loose(&subject, &Value::from("member_of")) {
            if php::method_exists(&[expression_builder, &Value::from("memberOf")])?.is_truthy() {
                return expression_builder.call("memberOf", &[value, field]);
            }
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("The memberOf method is not supported by %s"),
                    &php::get_class(&[expression_builder])?,
                ])?],
            )?);
        }
        Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Could not get an expression for type \"%s\"!"),
                type_,
            ])?],
        )?)
    }
}
