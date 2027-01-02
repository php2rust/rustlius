//! A query builder.
//!
//! The builder of the ORM belongs to one thread, and a PHP value does not.
//! So the object keeps the calls, and does them again on a new builder when
//! it needs the query. An error of a wrong call comes at that time.
//!
//! Upstream: doctrine/orm src/QueryBuilder.php

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use php_class::{Outcome, Php as _, php};
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::query::context::Hint;
use php2rs_doctrine_orm::query::expr::{Order, OrderBy};
use php2rs_doctrine_orm::query_builder::{QueryBuilder, Sort};
use symfony_doctrine_bridge::form::choice_list::MakeQueryBuilder;
use symfony_doctrine_bridge::form::values::{make_query_builders_with, register_query_builder};

use crate::arguments::{array, optional_int, optional_text, parameter_type, text, value};
use crate::connection::texts;
use crate::criteria::{copy, criteria_of};
use crate::query::{object_of as query_object, parameter_name, parameter_objects, parameters_of};
use crate::{add_methods, expr, manager, query};

const CLASS: &str = "Doctrine\\ORM\\QueryBuilder";

/// A call: the name in lower case and the arguments.
type Step = (&'static str, Vec<Value>);

struct BuilderObject {
    /// Makes the builder that gets the calls.
    base: MakeQueryBuilder,
    /// The manager; not known for a builder of a library.
    manager: Option<Arc<dyn EntityManagerInterface>>,
    steps: Mutex<Vec<Step>>,
}

impl fmt::Debug for BuilderObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BuilderObject")
            .field("steps", &self.steps())
            .finish_non_exhaustive()
    }
}

pub(crate) fn object_of(manager: &Arc<dyn EntityManagerInterface>) -> Value {
    let base = Arc::clone(manager);
    Value::new_object(BuilderObject {
        base: Arc::new(move || Ok(base.create_query_builder())),
        manager: Some(Arc::clone(manager)),
        steps: Mutex::default(),
    })
}

/// The object for a builder of a library.
fn value_of(base: MakeQueryBuilder) -> Value {
    Value::new_object(BuilderObject {
        base,
        manager: None,
        steps: Mutex::default(),
    })
}

/// The builder of the ORM with the calls of a PHP value.
pub fn builder_of(value: &Value) -> Option<Outcome<QueryBuilder>> {
    let object = value.as_object()?.downcast_ref::<BuilderObject>()?;
    Some(object.make())
}

/// What makes the builder of a PHP value, for the `query_builder` option of a
/// form type.
fn maker_of(value: &Value) -> Option<MakeQueryBuilder> {
    let object = value.as_object()?;
    object.downcast_ref::<BuilderObject>()?;
    let object = Arc::clone(object);
    Some(Arc::new(move || {
        match object.downcast_ref::<BuilderObject>() {
            Some(builder) => builder.make(),
            None => Err(not_a_builder(&object)),
        }
    }))
}

/// The error for a builder that another crate made: a call on it would be
/// lost.
fn not_a_builder(object: &Object) -> Thrown {
    let message = format!("{} is no query builder of the application", object.class());
    Thrown::new("LogicException", message, 0)
}

fn list(values: impl IntoIterator<Item = String>) -> Value {
    PhpArray::list(values.into_iter().map(|value| Value::from(value.as_str()))).into()
}

impl BuilderObject {
    fn steps(&self) -> MutexGuard<'_, Vec<Step>> {
        self.steps.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn make(&self) -> Outcome<QueryBuilder> {
        let mut builder = (self.base)()?;
        let steps = self.steps().clone();
        for (name, arguments) in &steps {
            apply(&mut builder, name, arguments)?;
        }
        Ok(builder)
    }

    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        Ok(Some(match name {
            "expr" => expr::object(),
            "getentitymanager" => match &self.manager {
                Some(manager) => manager::object_of(manager),
                None => {
                    let message = "The manager of this query builder is not known.";
                    return Err(Thrown::new("LogicException", message, 0));
                }
            },
            "getquery" => query_object(self.make()?.get_query()?),
            "getdql" | "__tostring" => self.make()?.get_dql()?.as_str().into(),
            "getrootalias" => self.make()?.get_root_alias()?.as_str().into(),
            "getrootaliases" => list(self.make()?.get_root_aliases()?),
            "getallaliases" => list(self.make()?.get_all_aliases()?),
            "getrootentities" => list(self.make()?.get_root_entities()?),
            "getdqlpart" => self.make()?.get_dql_part(&text(arguments, 0)?),
            "getdqlparts" => self.make()?.get_dql_parts().into(),
            "getmaxresults" => self
                .make()?
                .get_max_results()
                .map_or(Value::Null, Value::from),
            "getfirstresult" => self.make()?.get_first_result().into(),
            "getparameter" => {
                let builder = self.make()?;
                builder
                    .get_parameter(parameter_name(&value(arguments, 0))?)
                    .map_or(Value::Null, |parameter| parameter.get_value().clone())
            }
            "getparameters" => parameter_objects(self.make()?.get_parameters()),
            _ => return Ok(None),
        }))
    }
}

impl PhpObject for BuilderObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}

/// The condition of a join, and its type.
type Condition = (Option<String>, Option<Value>, Option<String>);

fn condition(arguments: &[Value]) -> Outcome<Condition> {
    Ok((
        optional_text(arguments, 2)?,
        arguments.get(3).filter(|value| !value.is_null()).cloned(),
        optional_text(arguments, 4)?,
    ))
}

/// `$sort`: an expression or the name of a field.
fn sort(arguments: &[Value]) -> Outcome<(Sort, Option<Order>)> {
    let first = value(arguments, 0);
    let order_by = first
        .as_object()
        .and_then(|object| object.downcast_ref::<OrderBy>());
    let sort = match order_by {
        Some(order_by) => Sort::OrderBy(order_by.clone()),
        None => first.text()?.into(),
    };
    Ok((
        sort,
        optional_text(arguments, 1)?.map(|order| order.as_str().into()),
    ))
}

fn apply(builder: &mut QueryBuilder, name: &str, arguments: &[Value]) -> Outcome<()> {
    // `select(['a', 'b'])` is the same as `select('a', 'b')`.
    let all = || match arguments {
        [Value::Array(all)] => all.values().cloned().collect(),
        all => all.to_vec(),
    };
    match name {
        "select" => builder.select(all())?,
        "addselect" => builder.add_select(all())?,
        "distinct" => builder.distinct(arguments.first().is_none_or(Value::is_truthy)),
        "delete" => builder.delete(
            optional_text(arguments, 0)?.as_deref(),
            optional_text(arguments, 1)?.as_deref(),
        )?,
        "update" => builder.update(
            optional_text(arguments, 0)?.as_deref(),
            optional_text(arguments, 1)?.as_deref(),
        )?,
        "from" => builder.from(
            &text(arguments, 0)?,
            &text(arguments, 1)?,
            optional_text(arguments, 2)?.as_deref(),
        )?,
        "indexby" => builder.index_by(&text(arguments, 0)?, &text(arguments, 1)?)?,
        "join" | "innerjoin" | "leftjoin" => join(builder, name, arguments)?,
        "set" => builder.set(&text(arguments, 0)?, value(arguments, 1))?,
        "where" => builder.r#where(arguments.to_vec())?,
        "andwhere" => builder.and_where(arguments.to_vec())?,
        "orwhere" => builder.or_where(arguments.to_vec())?,
        "having" => builder.having(arguments.to_vec())?,
        "andhaving" => builder.and_having(arguments.to_vec())?,
        "orhaving" => builder.or_having(arguments.to_vec())?,
        "groupby" | "addgroupby" => {
            let names = texts(arguments)?;
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            if name == "groupby" {
                builder.group_by(&names)?
            } else {
                builder.add_group_by(&names)?
            }
        }
        "orderby" => {
            let (sort, order) = sort(arguments)?;
            builder.order_by(sort, order)?
        }
        "addorderby" => {
            let (sort, order) = sort(arguments)?;
            builder.add_order_by(sort, order)?
        }
        "addcriteria" => builder.add_criteria(&criteria_of(&value(arguments, 0))?)?,
        "setparameter" => builder.set_parameter(
            parameter_name(&value(arguments, 0))?,
            value(arguments, 1),
            parameter_type(&value(arguments, 2))?,
        ),
        "setparameters" => builder.set_parameters(parameters_of(&array(arguments, 0))?),
        "setfirstresult" => builder.set_first_result(optional_int(arguments, 0)),
        "setmaxresults" => builder.set_max_results(optional_int(arguments, 0))?,
        "sethint" => builder.set_hint(&text(arguments, 0)?, Hint::Value(value(arguments, 1))),
        "resetdqlpart" => builder.reset_dql_part(&text(arguments, 0)?),
        "add" => builder.add(
            &text(arguments, 0)?,
            value(arguments, 1),
            value(arguments, 2).is_truthy(),
        )?,
        _ => {
            let message = format!("Call to undefined method {CLASS}::{name}()");
            return Err(Thrown::new("Error", message, 0));
        }
    };
    Ok(())
}

fn join<'a>(
    builder: &'a mut QueryBuilder,
    name: &str,
    arguments: &[Value],
) -> Outcome<&'a mut QueryBuilder> {
    let (target, alias) = (text(arguments, 0)?, text(arguments, 1)?);
    let (kind, condition, index) = condition(arguments)?;
    if name == "leftjoin" {
        builder.left_join(
            &target,
            &alias,
            kind.as_deref(),
            condition,
            index.as_deref(),
        )
    } else {
        builder.inner_join(
            &target,
            &alias,
            kind.as_deref(),
            condition,
            index.as_deref(),
        )
    }
}
fn step(this: &Object, name: &'static str, arguments: &[Value]) -> Outcome {
    let builder = this
        .downcast_ref::<BuilderObject>()
        .ok_or_else(|| not_a_builder(this))?;
    builder.steps().push((name, arguments.to_vec()));
    Ok(Value::Object(Arc::clone(this)))
}

/// The methods that return `$this`.
macro_rules! steps {
    ($($php:literal => $name:literal,)+) => {
        &[$(($php, |this, arguments| step(this, $name, arguments)),)+]
    };
}

pub(crate) fn declare() {
    query::declare();
    register_query_builder(maker_of);
    make_query_builders_with(value_of);
    add_methods(
        CLASS,
        steps! {
            "select" => "select",
            "addSelect" => "addselect",
            "distinct" => "distinct",
            "delete" => "delete",
            "update" => "update",
            "from" => "from",
            "indexBy" => "indexby",
            "join" => "join",
            "innerJoin" => "innerjoin",
            "leftJoin" => "leftjoin",
            "set" => "set",
            "where" => "where",
            "andWhere" => "andwhere",
            "orWhere" => "orwhere",
            "having" => "having",
            "andHaving" => "andhaving",
            "orHaving" => "orhaving",
            "groupBy" => "groupby",
            "addGroupBy" => "addgroupby",
            "orderBy" => "orderby",
            "addOrderBy" => "addorderby",
            "setParameter" => "setparameter",
            "setParameters" => "setparameters",
            "setFirstResult" => "setfirstresult",
            "setMaxResults" => "setmaxresults",
            "setHint" => "sethint",
            "resetDQLPart" => "resetdqlpart",
            "add" => "add",
        },
    );
    add_methods(
        CLASS,
        &[("addCriteria", |this, arguments| {
            step(this, "addcriteria", &[copy(&value(arguments, 0))?])
        })],
    );
    php::register_cloner(CLASS, |value| {
        let builder = value.as_object()?.downcast_ref::<BuilderObject>()?;
        Some(Value::new_object(BuilderObject {
            base: Arc::clone(&builder.base),
            manager: builder.manager.clone(),
            steps: Mutex::new(builder.steps().clone()),
        }))
    });
}
