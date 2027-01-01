//! The expressions of a query builder.
//!
//! Upstream: doctrine/orm src/Query/Expr.php

use php_class::Outcome;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_doctrine_orm::query::Expr;

use crate::arguments::{optional_int, text, value};

const CLASS: &str = "Doctrine\\ORM\\Query\\Expr";

#[derive(Debug)]
struct ExprObject;

pub(crate) fn object() -> Value {
    Value::new_object(ExprObject)
}

fn call(name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
    let expr = Expr::new();
    let (x, y) = (value(arguments, 0), value(arguments, 1));
    Ok(Some(match name {
        "andx" => expr.and_x(arguments.to_vec())?.into(),
        "orx" => expr.or_x(arguments.to_vec())?.into(),
        "asc" => expr.asc(&text(arguments, 0)?).into(),
        "desc" => expr.desc(&text(arguments, 0)?).into(),
        "eq" => expr.eq(x, y).into(),
        "neq" => expr.neq(x, y).into(),
        "lt" => expr.lt(x, y).into(),
        "lte" => expr.lte(x, y).into(),
        "gt" => expr.gt(x, y).into(),
        "gte" => expr.gte(x, y).into(),
        "avg" => expr.avg(x).into(),
        "max" => expr.max(x).into(),
        "min" => expr.min(x).into(),
        "count" => expr.count(x).into(),
        "countdistinct" => Value::String(expr.count_distinct(arguments)?),
        "exists" => expr.exists(x).into(),
        "all" => expr.all(x).into(),
        "some" => expr.some(x).into(),
        "any" => expr.any(x).into(),
        "not" => expr.not(x).into(),
        "abs" => expr.abs(x).into(),
        "mod" => expr.r#mod(x, y).into(),
        "prod" => expr.prod(x, y).into(),
        "diff" => expr.diff(x, y).into(),
        "sum" => expr.sum(x, y).into(),
        "quot" => expr.quot(x, y).into(),
        "sqrt" => expr.sqrt(x).into(),
        "in" => expr.r#in(&text(arguments, 0)?, y)?.into(),
        "notin" => expr.not_in(&text(arguments, 0)?, y)?.into(),
        "isnull" => expr.is_null(&text(arguments, 0)?).as_str().into(),
        "isnotnull" => expr.is_not_null(&text(arguments, 0)?).as_str().into(),
        "like" => expr.like(&text(arguments, 0)?, y).into(),
        "notlike" => expr.not_like(&text(arguments, 0)?, y).into(),
        "concat" => expr.concat(arguments.to_vec()).into(),
        "substring" => {
            let from = optional_int(arguments, 1).unwrap_or(0);
            expr.substring(x, from, optional_int(arguments, 2)).into()
        }
        "lower" => expr.lower(x).into(),
        "upper" => expr.upper(x).into(),
        "length" => expr.length(x).into(),
        "literal" => expr.literal(x)?.into(),
        "between" => Value::String(expr.between(x, y, value(arguments, 2))?),
        "trim" => expr.trim(x).into(),
        "ismemberof" => expr
            .is_member_of(&text(arguments, 0)?, &text(arguments, 1)?)
            .into(),
        "isinstanceof" => expr
            .is_instance_of(&text(arguments, 0)?, &text(arguments, 1)?)
            .into(),
        _ => return Ok(None),
    }))
}

impl PhpObject for ExprObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}
