//! `ExpressionBuilder`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Doctrine/ORM/ExpressionBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Doctrine\ORM\ExpressionBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Grid\Data\MemberOfAwareExpressionBuilderInterface",
            r"Sylius\Component\Grid\Data\ExpressionBuilderInterface",
        ])
        .import(&[r"Doctrine\ORM\QueryBuilder"])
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
        .method("memberOf($value, string $field)", member_of)
        .method("in(string $field, array $values)", in_)
        .method("notIn(string $field, array $values)", not_in)
        .method("isNull(string $field)", is_null)
        .method("isNotNull(string $field)", is_not_null)
        .method("like(string $field, string $pattern)", like)
        .method("notLike(string $field, string $pattern)", not_like)
        .method("orderBy(string $field, string $direction)", order_by)
        .method("addOrderBy(string $field, string $direction)", add_order_by)
        .method(
            "private getParameterName(string $field): string",
            get_parameter_name,
        )
        .method(
            "private hasParameterName(string $parameterName): bool",
            has_parameter_name,
        )
        .method("private adjustField(string $field): string", adjust_field)
        .method(
            "private resolveFieldByAddingJoins(string $field): string",
            resolve_field_by_adding_joins,
        )
        .method(
            "private getFieldDetails(string $field): array",
            get_field_details,
        )
        .register();
}

/// `andX()`.
fn and_x(this: &Value, args: &[Value]) -> Outcome {
    let expressions = php::rest(args, 0);
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "andX",
        &php::values(&expressions)?.iter().collect::<Vec<_>>(),
    )
}

/// `orX()`.
fn or_x(this: &Value, args: &[Value]) -> Outcome {
    let expressions = php::rest(args, 0);
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "orX",
        &php::values(&expressions)?.iter().collect::<Vec<_>>(),
    )
}

/// `comparison()`.
fn comparison(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let operator = &args[1];
    let value = &args[2];
    let parameter_name = this.call("getParameterName", &[field])?;
    this.get("queryBuilder")?
        .call("setParameter", &[&parameter_name, value])?;
    construct(
        r"Doctrine\ORM\Query\Expr\Comparison",
        &[
            field,
            operator,
            &php::concat(&[&Value::from(":"), &parameter_name])?,
        ],
    )
}

/// `equals()`.
fn equals(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let value = &args[1];
    field = this.call("adjustField", &[&field])?;
    let parameter_name = this.call("getParameterName", &[&field])?;
    this.get("queryBuilder")?
        .call("setParameter", &[&parameter_name, value])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "eq",
        &[
            &this.call("resolveFieldByAddingJoins", &[&field])?,
            &php::concat(&[&Value::from(":"), &parameter_name])?,
        ],
    )
}

/// `notEquals()`.
fn not_equals(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let value = &args[1];
    field = this.call("adjustField", &[&field])?;
    let parameter_name = this.call("getParameterName", &[&field])?;
    this.get("queryBuilder")?
        .call("setParameter", &[&parameter_name, value])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "neq",
        &[
            &this.call("resolveFieldByAddingJoins", &[&field])?,
            &php::concat(&[&Value::from(":"), &parameter_name])?,
        ],
    )
}

/// `lessThan()`.
fn less_than(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let value = &args[1];
    field = this.call("adjustField", &[&field])?;
    let parameter_name = this.call("getParameterName", &[&field])?;
    this.get("queryBuilder")?
        .call("setParameter", &[&parameter_name, value])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "lt",
        &[
            &this.call("resolveFieldByAddingJoins", &[&field])?,
            &php::concat(&[&Value::from(":"), &parameter_name])?,
        ],
    )
}

/// `lessThanOrEqual()`.
fn less_than_or_equal(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let value = &args[1];
    field = this.call("adjustField", &[&field])?;
    let parameter_name = this.call("getParameterName", &[&field])?;
    this.get("queryBuilder")?
        .call("setParameter", &[&parameter_name, value])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "lte",
        &[
            &this.call("resolveFieldByAddingJoins", &[&field])?,
            &php::concat(&[&Value::from(":"), &parameter_name])?,
        ],
    )
}

/// `greaterThan()`.
fn greater_than(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let value = &args[1];
    field = this.call("adjustField", &[&field])?;
    let parameter_name = this.call("getParameterName", &[&field])?;
    this.get("queryBuilder")?
        .call("setParameter", &[&parameter_name, value])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "gt",
        &[
            &this.call("resolveFieldByAddingJoins", &[&field])?,
            &php::concat(&[&Value::from(":"), &parameter_name])?,
        ],
    )
}

/// `greaterThanOrEqual()`.
fn greater_than_or_equal(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let value = &args[1];
    field = this.call("adjustField", &[&field])?;
    let parameter_name = this.call("getParameterName", &[&field])?;
    this.get("queryBuilder")?
        .call("setParameter", &[&parameter_name, value])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "gte",
        &[
            &this.call("resolveFieldByAddingJoins", &[&field])?,
            &php::concat(&[&Value::from(":"), &parameter_name])?,
        ],
    )
}

/// `memberOf()`.
fn member_of(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let mut field = args[1].clone();
    field = this.call("adjustField", &[&field])?;
    let parameter_name = this.call("getParameterName", &[&field])?;
    this.get("queryBuilder")?
        .call("setParameter", &[&parameter_name, value])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "isMemberOf",
        &[
            &php::concat(&[&Value::from(":"), &parameter_name])?,
            &this.call("resolveFieldByAddingJoins", &[&field])?,
        ],
    )
}

/// `in()`.
fn in_(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let values = &args[1];
    field = this.call("adjustField", &[&field])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "in",
        &[&this.call("resolveFieldByAddingJoins", &[&field])?, values],
    )
}

/// `notIn()`.
fn not_in(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let values = &args[1];
    field = this.call("adjustField", &[&field])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "notIn",
        &[&this.call("resolveFieldByAddingJoins", &[&field])?, values],
    )
}

/// `isNull()`.
fn is_null(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    field = this.call("adjustField", &[&field])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "isNull",
        &[&this.call("resolveFieldByAddingJoins", &[&field])?],
    )
}

/// `isNotNull()`.
fn is_not_null(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    field = this.call("adjustField", &[&field])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "isNotNull",
        &[&this.call("resolveFieldByAddingJoins", &[&field])?],
    )
}

/// `like()`.
fn like(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let pattern = &args[1];
    field = this.call("adjustField", &[&field])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "like",
        &[
            &php::strval(&this.get("queryBuilder")?.call("expr", &[])?.call(
                "lower",
                &[&this.call("resolveFieldByAddingJoins", &[&field])?],
            )?)?,
            &this
                .get("queryBuilder")?
                .call("expr", &[])?
                .call("literal", &[&php::strtolower(&[pattern])?])?,
        ],
    )
}

/// `notLike()`.
fn not_like(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let pattern = &args[1];
    field = this.call("adjustField", &[&field])?;
    this.get("queryBuilder")?.call("expr", &[])?.call(
        "notLike",
        &[
            &php::strval(&this.get("queryBuilder")?.call("expr", &[])?.call(
                "lower",
                &[&this.call("resolveFieldByAddingJoins", &[&field])?],
            )?)?,
            &this
                .get("queryBuilder")?
                .call("expr", &[])?
                .call("literal", &[&php::strtolower(&[pattern])?])?,
        ],
    )
}

/// `orderBy()`.
fn order_by(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let direction = &args[1];
    field = this.call("adjustField", &[&field])?;
    this.get("queryBuilder")?.call(
        "orderBy",
        &[
            &this.call("resolveFieldByAddingJoins", &[&field])?,
            direction,
        ],
    )
}

/// `addOrderBy()`.
fn add_order_by(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let direction = &args[1];
    field = this.call("adjustField", &[&field])?;
    this.get("queryBuilder")?.call(
        "addOrderBy",
        &[
            &this.call("resolveFieldByAddingJoins", &[&field])?,
            direction,
        ],
    )
}

/// `getParameterName()`.
fn get_parameter_name(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let mut parameter_name = php::strval(&php::preg_replace(&[
        &Value::from(r"/\W/"),
        &Value::from("_"),
        field,
    ])?)?;
    let i = Value::from(1);
    while this
        .call("hasParameterName", &[&parameter_name])?
        .is_truthy()
    {
        parameter_name = php::concat(&[&parameter_name, &i])?;
    }
    Ok(parameter_name)
}

/// `hasParameterName()`.
fn has_parameter_name(this: &Value, args: &[Value]) -> Outcome {
    let parameter_name = &args[0];
    Ok(Value::from(
        !this
            .get("queryBuilder")?
            .call("getParameter", &[parameter_name])?
            .is_null(),
    ))
}

/// `adjustField()`.
fn adjust_field(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let root_alias = this
        .get("queryBuilder")?
        .call("getRootAliases", &[])?
        .item(&Value::from(0))?;
    if same(
        &Value::from(0),
        &php::strpos(&[field, &php::concat(&[&root_alias, &Value::from(".")])?])?,
    ) {
        return php::substr_replace(&[
            field,
            &Value::from(""),
            &Value::from(0),
            &ops::add(&php::strlen(&[&root_alias])?, &Value::from(1))?,
        ]);
    }
    Ok(field.clone())
}

/// `resolveFieldByAddingJoins()`.
fn resolve_field_by_adding_joins(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let mut exploded_field;
    let list = this.call("getFieldDetails", &[&field])?;
    field = list.item(&Value::from(0))?;
    let class_name = list.item(&Value::from(1))?;
    let mut metadata = this
        .get("queryBuilder")?
        .call("getEntityManager", &[])?
        .call("getClassMetadata", &[&class_name])?;
    'path: while same(
        &php::count(&[&{
            exploded_field = php::explode(&[&Value::from("."), &field, &Value::from(3)])?;
            exploded_field.clone()
        }])?,
        &Value::from(3),
    ) {
        let list = exploded_field.clone();
        let root_field = list.item(&Value::from(0))?;
        let association_field = list.item(&Value::from(1))?;
        let remainder = list.item(&Value::from(2))?;
        if metadata
            .get("embeddedClasses")?
            .has_item(&association_field)?
        {
            break;
        }
        let target_entity = metadata
            .call("getAssociationMapping", &[&association_field])?
            .item(&Value::from("targetEntity"))?;
        metadata = this
            .get("queryBuilder")?
            .call("getEntityManager", &[])?
            .call("getClassMetadata", &[&target_entity])?;
        let root_and_association_field =
            php::sprintf(&[&Value::from("%s.%s"), &root_field, &association_field])?;
        let join_dql_part = this
            .get("queryBuilder")?
            .call("getDQLPart", &[&Value::from("join")])?;
        let joins = php::array_merge(
            &php::values(&php::array_merge(&[
                &Value::from(php_array![Value::from(PhpArray::new())]),
                &php::to_array(&php::array_values(&[&join_dql_part])?)?,
            ])?)?
            .iter()
            .collect::<Vec<_>>(),
        )?;
        for (_, join) in joins.pairs()? {
            if same(&join.call("getJoin", &[])?, &root_and_association_field) {
                field = php::sprintf(&[
                    &Value::from("%s.%s"),
                    &php::strval(&join.call("getAlias", &[])?)?,
                    &remainder,
                ])?;
                continue 'path;
            }
        }
        let association_alias = php::str_replace(&[
            &Value::from(php_array!["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]),
            &Value::from(php_array!["g", "h", "i", "j", "k", "l", "m", "n", "o", "p"]),
            &php::md5(&[&root_and_association_field])?,
        ])?;
        this.get("queryBuilder")?.call(
            "innerJoin",
            &[&root_and_association_field, &association_alias],
        )?;
        field = php::sprintf(&[&Value::from("%s.%s"), &association_alias, &remainder])?;
    }
    Ok(field)
}

/// `getFieldDetails()`.
fn get_field_details(this: &Value, args: &[Value]) -> Outcome {
    let mut field = args[0].clone();
    let mut exploded_field;
    let mut root_field = php::explode(&[&Value::from("."), &field])?.item(&Value::from(0))?;
    if !php::in_array(&[
        &root_field,
        &this.get("queryBuilder")?.call("getAllAliases", &[])?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        field = php::sprintf(&[
            &Value::from("%s.%s"),
            &this
                .get("queryBuilder")?
                .call("getRootAliases", &[])?
                .item(&Value::from(0))?,
            &field,
        ])?;
    }
    let join_dql_part = this
        .get("queryBuilder")?
        .call("getDQLPart", &[&Value::from("join")])?;
    let joins = php::array_merge(
        &php::values(&php::array_merge(&[
            &Value::from(php_array![Value::from(PhpArray::new())]),
            &php::to_array(&php::array_values(&[&join_dql_part])?)?,
        ])?)?
        .iter()
        .collect::<Vec<_>>(),
    )?;
    'path: while ({
        exploded_field = php::explode(&[&Value::from("."), &field, &Value::from(2)])?;
        exploded_field.clone()
    })
    .is_truthy()
    {
        root_field = exploded_field.item(&Value::from(0))?;
        let remainder = match exploded_field.item(&Value::from(1))? {
            Value::Null => "".into(),
            value => value,
        };
        if php::in_array(&[
            &root_field,
            &this.get("queryBuilder")?.call("getRootAliases", &[])?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            break;
        }
        for (_, join) in joins.pairs()? {
            if same(&join.call("getAlias", &[])?, &root_field) {
                let join_subject = join.call("getJoin", &[])?;
                if php::class_exists(&[&join_subject])?.is_truthy() {
                    return Ok(Value::from(php_array![field.clone(), join_subject.clone()]));
                }
                field = php::rtrim(&[
                    &php::sprintf(&[&Value::from("%s.%s"), &join_subject, &remainder])?,
                    &Value::from("."),
                ])?;
                continue 'path;
            }
        }
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Could not get mapping for \"%s\"."),
                &field,
            ])?],
        )?);
    }
    let froms = this
        .get("queryBuilder")?
        .call("getDQLPart", &[&Value::from("from")])?;
    for (_, from) in froms.pairs()? {
        if same(&from.call("getAlias", &[])?, &root_field) {
            return Ok(Value::from(php_array![
                field.clone(),
                from.call("getFrom", &[])?
            ]));
        }
    }
    Err(php::exception(
        "RuntimeException",
        &[&php::sprintf(&[
            &Value::from("Could not get metadata for \"%s\"."),
            &root_field,
        ])?],
    )?)
}
