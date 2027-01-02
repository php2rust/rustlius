//! The criteria of a collection, a repository or a query builder.
//!
//! Upstream: doctrine/collections src/Criteria.php
//! Upstream: doctrine/collections src/ExpressionBuilder.php

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use php_class::{Outcome, Php as _, php, register_static_method};
use php2rs_compatibility_tools::value::object::ArrayIterator;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_collections::expr::Expression;
use php2rs_doctrine_collections::{Criteria, Direction, Order, SortDirection};
use php2rs_doctrine_orm::collection_object;
use php2rs_doctrine_orm::run_now::run_now;

use crate::add_methods;
use crate::arguments::{array, optional_int, text, value};

const CLASS: &str = "Doctrine\\Common\\Collections\\Criteria";
const BUILDER: &str = "Doctrine\\Common\\Collections\\ExpressionBuilder";

/// The classes of the collections that `matching()` can filter.
const COLLECTIONS: [&str; 3] = [
    "Doctrine\\Common\\Collections\\ArrayCollection",
    "Doctrine\\ORM\\PersistentCollection",
    "Doctrine\\ORM\\LazyCriteriaCollection",
];

/// `Doctrine\Common\Collections\Criteria`.
#[derive(Debug)]
struct CriteriaObject(Mutex<Criteria>);

/// `Doctrine\Common\Collections\ExpressionBuilder`.
#[derive(Debug)]
struct BuilderObject;

/// An object of `Doctrine\Common\Collections\Expr`.
#[derive(Debug)]
struct ExpressionObject(Expression);

fn object_of(criteria: Criteria) -> Value {
    Value::new_object(CriteriaObject(Mutex::new(criteria)))
}

impl CriteriaObject {
    fn criteria(&self) -> MutexGuard<'_, Criteria> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The criteria of a PHP value.
pub(crate) fn criteria_of(value: &Value) -> Outcome<Criteria> {
    let object = value.as_object();
    object
        .and_then(|object| object.downcast_ref::<CriteriaObject>())
        .map(|object| object.criteria().clone())
        .ok_or_else(|| wrong_type(CLASS, value))
}

/// A copy of the criteria, which later changes of `value` do not touch.
pub(crate) fn copy(value: &Value) -> Outcome {
    criteria_of(value).map(object_of)
}

fn expression_of(value: &Value) -> Outcome<Expression> {
    let object = value.as_object();
    object
        .and_then(|object| object.downcast_ref::<ExpressionObject>())
        .map(|object| object.0.clone())
        .ok_or_else(|| wrong_type("Doctrine\\Common\\Collections\\Expr\\Expression", value))
}

fn wrong_type(expected: &str, value: &Value) -> Thrown {
    let message = format!(
        "Argument must be of type {expected}, {} given",
        value.debug_type()
    );
    Thrown::new("TypeError", message, 0)
}

/// The orderings: a field with a case of `Order` or `SortDirection`.
fn orderings(values: &PhpArray) -> Outcome<Vec<(String, Direction)>> {
    values
        .iter()
        .map(|(field, direction)| {
            let class = direction.as_object().map(|case| case.class().to_owned());
            let is_order = class.as_deref() == Some("Doctrine\\Common\\Collections\\Order");
            if !is_order && class.as_deref() != Some("SortDirection") {
                return Err(wrong_type("SortDirection", direction));
            }
            let is_descending = direction.get("name")?.text()? == "Descending";
            let direction = match (is_order, is_descending) {
                (true, false) => Order::Ascending.into(),
                (true, true) => Order::Descending.into(),
                (false, false) => SortDirection::Ascending.into(),
                (false, true) => SortDirection::Descending.into(),
            };
            Ok((field.to_value().text()?, direction))
        })
        .collect()
}

impl PhpObject for CriteriaObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, _: &[Value]) -> Option<Outcome> {
        let criteria = self.criteria();
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "expr" => Value::new_object(BuilderObject),
            "getwhereexpression" => {
                let expression = criteria.get_where_expression();
                expression.map_or(Value::Null, |expression| {
                    Value::new_object(ExpressionObject(expression.clone()))
                })
            }
            "getfirstresult" => criteria.get_first_result().map_or(Value::Null, Value::from),
            "getmaxresults" => criteria.get_max_results().map_or(Value::Null, Value::from),
            _ => return None,
        }))
    }
}

impl PhpObject for BuilderObject {
    fn class(&self) -> &str {
        BUILDER
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        let made = build(&name.to_ascii_lowercase(), arguments).transpose()?;
        Some(made.map(|expression| Value::new_object(ExpressionObject(expression))))
    }
}

fn build(name: &str, arguments: &[Value]) -> Outcome<Option<Expression>> {
    let builder = Criteria::expr();
    let expressions = || {
        arguments
            .iter()
            .map(expression_of)
            .collect::<Outcome<Vec<_>>>()
    };
    match name {
        "andx" => return Ok(Some(builder.and_x(expressions()?)?.into())),
        "orx" => return Ok(Some(builder.or_x(expressions()?)?.into())),
        "not" => {
            let expression = expression_of(&value(arguments, 0))?;
            return Ok(Some(builder.not(expression)?.into()));
        }
        _ => {}
    }
    let (field, operand) = (text(arguments, 0), value(arguments, 1));
    let comparison = match name {
        "eq" => builder.eq(&field?, operand),
        "gt" => builder.gt(&field?, operand),
        "lt" => builder.lt(&field?, operand),
        "gte" => builder.gte(&field?, operand),
        "lte" => builder.lte(&field?, operand),
        "neq" => builder.neq(&field?, operand),
        "isnull" => builder.is_null(&field?),
        "isnotnull" => builder.is_not_null(&field?),
        "in" => builder.r#in(&field?, array(arguments, 1)),
        "notin" => builder.not_in(&field?, array(arguments, 1)),
        "contains" => builder.contains(&field?, operand),
        "memberof" => builder.member_of(&field?, operand),
        "startswith" => builder.starts_with(&field?, operand),
        "endswith" => builder.ends_with(&field?, operand),
        _ => return Ok(None),
    };
    Ok(Some(comparison.into()))
}

impl PhpObject for ExpressionObject {
    fn class(&self) -> &str {
        match self.0 {
            Expression::Comparison(_) => "Doctrine\\Common\\Collections\\Expr\\Comparison",
            Expression::Composite(_) => "Doctrine\\Common\\Collections\\Expr\\CompositeExpression",
            Expression::Value(_) => "Doctrine\\Common\\Collections\\Expr\\Value",
        }
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class.eq_ignore_ascii_case(self.class())
            || class.eq_ignore_ascii_case("Doctrine\\Common\\Collections\\Expr\\Expression")
    }
}

/// Changes the criteria and gives `$this`.
fn change(this: &Object, change: impl FnOnce(&mut Criteria) -> Outcome<()>) -> Outcome {
    if let Some(object) = this.downcast_ref::<CriteriaObject>() {
        change(&mut object.criteria())?;
    }
    Ok(Value::Object(Arc::clone(this)))
}

pub(crate) fn declare() {
    register_static_method(CLASS, "create", |_| Ok(object_of(Criteria::create())));
    register_static_method(CLASS, "expr", |_| Ok(Value::new_object(BuilderObject)));
    add_methods(
        CLASS,
        &[
            ("where", |this, arguments| {
                let expression = expression_of(&value(arguments, 0))?;
                change(this, |criteria| {
                    criteria.r#where(expression);
                    Ok(())
                })
            }),
            ("andWhere", |this, arguments| {
                let expression = expression_of(&value(arguments, 0))?;
                change(this, |criteria| criteria.and_where(expression).map(drop))
            }),
            ("orWhere", |this, arguments| {
                let expression = expression_of(&value(arguments, 0))?;
                change(this, |criteria| criteria.or_where(expression).map(drop))
            }),
            ("orderBy", |this, arguments| {
                let orderings = orderings(&array(arguments, 0))?;
                change(this, |criteria| {
                    criteria.order_by(orderings);
                    Ok(())
                })
            }),
            ("setFirstResult", |this, arguments| {
                change(this, |criteria| {
                    criteria.set_first_result(optional_int(arguments, 0).unwrap_or(0));
                    Ok(())
                })
            }),
            ("setMaxResults", |this, arguments| {
                change(this, |criteria| {
                    criteria.set_max_results(optional_int(arguments, 0));
                    Ok(())
                })
            }),
        ],
    );
    php::register_cloner(CLASS, |value| copy(value).ok());
    for class in COLLECTIONS {
        add_methods(class, &[("matching", matching), ("getIterator", iterator)]);
    }
}

fn matching(this: &Object, arguments: &[Value]) -> Outcome {
    let criteria = criteria_of(&value(arguments, 0))?;
    let collection = Value::Object(Arc::clone(this));
    run_now(collection_object::matching(&collection, &criteria))
}

fn iterator(this: &Object, _: &[Value]) -> Outcome {
    let collection = Value::Object(Arc::clone(this));
    let elements = run_now(collection_object::to_array(&collection))?;
    Ok(Value::new_object(ArrayIterator::new(elements)))
}
