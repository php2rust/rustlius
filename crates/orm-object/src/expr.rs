//! The expressions of a query builder.
//!
//! Upstream: doctrine/orm src/Query/Expr.php

use std::sync::Arc;

use php_class::{Outcome, Php as _, register_constructor};
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::query::Expr;
use php2rs_doctrine_orm::query::expr::{
    Andx, Comparison, DqlExpression, From, Func, GroupBy, Join, Literal, Math, Order, OrderBy, Orx,
    Select,
};

use crate::arguments::{optional_int, text, value};

const CLASS: &str = "Doctrine\\ORM\\Query\\Expr";

#[derive(Debug)]
struct ExprObject;

pub(crate) fn object() -> Value {
    Value::new_object(ExprObject)
}

/// The `$this` of a method, as the expression that it is.
fn expression<E: PhpObject>(this: &Object) -> Outcome<&E> {
    let refused = || Thrown::new("TypeError", "This is not an expression", 0);
    this.downcast_ref().ok_or_else(refused)
}

/// The protected property `name` of an expression.
fn property<E: PhpObject + DqlExpression>(this: &Object, name: &str) -> Outcome {
    let key = Key::from_bytes(format!("\0*\0{name}").as_bytes());
    let properties = expression::<E>(this)?.array_cast();
    Ok(properties.get(&key).cloned().unwrap_or(Value::Null))
}

fn parts<E: PhpObject + DqlExpression>(this: &Object, _: &[Value]) -> Outcome {
    property::<E>(this, "parts")
}

fn count<E: PhpObject + DqlExpression>(this: &Object, _: &[Value]) -> Outcome {
    let parts = property::<E>(this, "parts")?.pairs()?.len();
    Ok(i64::try_from(parts).unwrap_or(i64::MAX).into())
}

/// The methods of the classes that extend `Base`.
macro_rules! lists {
    ($($class:ident),*) => {
        $(crate::add_methods($class::CLASS, &[
            ("getParts", parts::<$class>),
            ("count", count::<$class>),
            ("add", |this, arguments| {
                expression::<$class>(this)?.add(value(arguments, 0))?;
                Ok(Value::Object(Arc::clone(this)))
            }),
            ("addMultiple", |this, arguments| {
                expression::<$class>(this)?.add_multiple(value(arguments, 0))?;
                Ok(Value::Object(Arc::clone(this)))
            }),
        ]);)*
    };
}

/// The functions that read one property.
macro_rules! getters {
    ($($class:ident { $($method:literal => $property:literal),* })*) => {
        $(crate::add_methods($class::CLASS, &[
            $(($method, |this, _| property::<$class>(this, $property)),)*
        ]);)*
    };
}

pub(crate) fn declare() {
    register_constructor(Comparison::CLASS, |arguments| {
        let [left, operator, right] = arguments else {
            return Err(Thrown::new(
                "ArgumentCountError",
                "Comparison needs 3 arguments",
                0,
            ));
        };
        let comparison = Comparison::new((*left).clone(), operator.text()?, (*right).clone());
        Ok(Value::new_object(comparison))
    });
    lists!(Andx, Orx, Select, GroupBy, Literal);
    crate::add_methods(
        OrderBy::CLASS,
        &[
            ("getParts", parts::<OrderBy>),
            ("count", count::<OrderBy>),
            ("add", |this, arguments| {
                let order = match value(arguments, 1) {
                    Value::Null => None,
                    order => Some(Order::from(order.text()?)),
                };
                expression::<OrderBy>(this)?.add(&text(arguments, 0)?, order);
                Ok(Value::Null)
            }),
        ],
    );
    getters! {
        Comparison {
            "getLeftExpr" => "leftExpr",
            "getOperator" => "operator",
            "getRightExpr" => "rightExpr"
        }
        From {
            "getFrom" => "from",
            "getAlias" => "alias",
            "getIndexBy" => "indexBy"
        }
        Func {
            "getName" => "name",
            "getArguments" => "arguments"
        }
        Join {
            "getJoinType" => "joinType",
            "getJoin" => "join",
            "getAlias" => "alias",
            "getConditionType" => "conditionType",
            "getCondition" => "condition",
            "getIndexBy" => "indexBy"
        }
        Math {
            "getLeftExpr" => "leftExpr",
            "getOperator" => "operator",
            "getRightExpr" => "rightExpr"
        }
    }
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
