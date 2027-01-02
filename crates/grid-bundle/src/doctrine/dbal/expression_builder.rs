//! `ExpressionBuilder`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Doctrine/DBAL/ExpressionBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Doctrine\DBAL\ExpressionBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Data\ExpressionBuilderInterface"])
        .import(&[r"Doctrine\DBAL\Query\QueryBuilder"])
        .property("private QueryBuilder $queryBuilder")
        .setter("__construct(QueryBuilder $queryBuilder)", "queryBuilder")
        .method("andX(...$expressions)", and_x)
        .method("orX(...$expressions)", or_x)
        .method(
            "comparison(string $field, string $operator, $value)",
            comparison,
        )
        .method("equals(string $field, $value)", equals)
        .method("notEquals(string $field, $value)", not_equals)
        .method("lessThan(string $field, $value)", less_than)
        .method("lessThanOrEqual(string $field, $value)", less_than_or_equal)
        .method("greaterThan(string $field, $value)", greater_than)
        .method(
            "greaterThanOrEqual(string $field, $value)",
            greater_than_or_equal,
        )
        .method("in(string $field, array $values)", in_)
        .method("notIn(string $field, array $values)", not_in)
        .method("isNull(string $field)", is_null)
        .method("isNotNull(string $field)", is_not_null)
        .method("like(string $field, string $pattern)", like)
        .method("notLike(string $field, string $pattern)", not_like)
        .method("orderBy(string $field, string $direction)", order_by)
        .method("addOrderBy(string $field, string $direction)", add_order_by)
        .method(
            "private createParameters(array $values): array",
            create_parameters,
        )
        .method(
            "private createParameter(mixed $value): string",
            create_parameter,
        )
        .register();
}

/// `andX()`.
fn and_x(this: &Value, args: &[Value]) -> Outcome {
    let expressions = php::rest(args, 0);
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "and",
        &php::values(&expressions)?.iter().collect::<Vec<_>>(),
    )
}

/// `orX()`.
fn or_x(this: &Value, args: &[Value]) -> Outcome {
    let expressions = php::rest(args, 0);
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("or", &php::values(&expressions)?.iter().collect::<Vec<_>>())
}

/// `comparison()`.
fn comparison(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let operator = &args[1];
    let value = &args[2];
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "comparison",
        &[field, operator, &this.call("createParameter", &[value])?],
    )
}

/// `equals()`.
fn equals(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let value = &args[1];
    this.get("queryBuilder")?
        .call("setParameter", &[field, value])?;
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("eq", &[field, &php::concat(&[&Value::from(":"), field])?])
}

/// `notEquals()`.
fn not_equals(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let value = &args[1];
    this.get("queryBuilder")?
        .call("setParameter", &[field, value])?;
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("neq", &[field, &php::concat(&[&Value::from(":"), field])?])
}

/// `lessThan()`.
fn less_than(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let value = &args[1];
    this.get("queryBuilder")?
        .call("setParameter", &[field, value])?;
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("lt", &[field, &php::concat(&[&Value::from(":"), field])?])
}

/// `lessThanOrEqual()`.
fn less_than_or_equal(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let value = &args[1];
    this.get("queryBuilder")?
        .call("setParameter", &[field, value])?;
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("lte", &[field, &php::concat(&[&Value::from(":"), field])?])
}

/// `greaterThan()`.
fn greater_than(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let value = &args[1];
    this.get("queryBuilder")?
        .call("setParameter", &[field, value])?;
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("gt", &[field, &php::concat(&[&Value::from(":"), field])?])
}

/// `greaterThanOrEqual()`.
fn greater_than_or_equal(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let value = &args[1];
    this.get("queryBuilder")?
        .call("setParameter", &[field, value])?;
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("gte", &[field, &php::concat(&[&Value::from(":"), field])?])
}

/// `in()`.
fn in_(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let values = &args[1];
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("in", &[field, &this.call("createParameters", &[values])?])
}

/// `notIn()`.
fn not_in(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let values = &args[1];
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "notIn",
        &[field, &this.call("createParameters", &[values])?],
    )
}

/// `isNull()`.
fn is_null(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("isNull", &[field])
}

/// `isNotNull()`.
fn is_not_null(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    this.get("queryBuilder")?
        .call("expr", &[])?
        .call("isNotNull", &[field])
}

/// `like()`.
fn like(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let pattern = &args[1];
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "like",
        &[
            field,
            &this
                .get("queryBuilder")?
                .call("expr", &[])?
                .call("literal", &[pattern])?,
        ],
    )
}

/// `notLike()`.
fn not_like(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let pattern = &args[1];
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "notLike",
        &[
            field,
            &this
                .get("queryBuilder")?
                .call("expr", &[])?
                .call("literal", &[pattern])?,
        ],
    )
}

/// `orderBy()`.
fn order_by(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let direction = &args[1];
    this.get("queryBuilder")?
        .call("orderBy", &[field, direction])
}

/// `addOrderBy()`.
fn add_order_by(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let direction = &args[1];
    this.get("queryBuilder")?
        .call("addOrderBy", &[field, direction])
}

/// `createParameters()`.
fn create_parameters(this: &Value, args: &[Value]) -> Outcome {
    let values = &args[0];
    php::array_map(&[
        &php::bound(this, "createParameter"),
        &php::array_values(&[values])?,
    ])
}

/// `createParameter()`.
fn create_parameter(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    this.get("queryBuilder")?.call(
        "createNamedParameter",
        &[
            value,
            &if php::is_int(&[value])?.is_truthy() {
                enum_case(r"Doctrine\DBAL\ParameterType", "INTEGER")?
            } else if php::is_bool(&[value])?.is_truthy() {
                enum_case(r"Doctrine\DBAL\ParameterType", "BOOLEAN")?
            } else {
                enum_case(r"Doctrine\DBAL\ParameterType", "STRING")?
            },
        ],
    )
}
