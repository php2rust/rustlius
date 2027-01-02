//! A DQL query.
//!
//! Upstream: doctrine/orm src/Query.php
//! Upstream: doctrine/orm src/AbstractQuery.php

use php_class::{Outcome, Php as _, collection, php, register_constructor};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::query::context::Hint;
use php2rs_doctrine_orm::query::{Parameter, ParameterName, Query, hydration_mode};
use php2rs_doctrine_orm::run_now::run_now;

use crate::arguments::{array, optional_int, parameter_type, text, type_value, value};
use crate::manager::manager_of;

pub(crate) const CLASS: &str = "Doctrine\\ORM\\Query";

struct QueryObject(Query);

impl std::fmt::Debug for QueryObject {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

pub(crate) fn object_of(query: Query) -> Value {
    Value::new_object(QueryObject(query))
}

/// The name of a parameter: a position or a text.
pub(crate) fn parameter_name(value: &Value) -> Outcome<ParameterName> {
    Ok(match value {
        Value::Int(position) => (*position).into(),
        value => value.text()?.into(),
    })
}

/// The hydration mode at `index`: a number or a name; `None` for `null`.
fn optional_mode(arguments: &[Value], index: usize) -> Outcome<Option<i64>> {
    Ok(match value(arguments, index) {
        Value::Null => None,
        Value::Int(mode) => Some(mode),
        name => Some(hydration_mode(&name.text()?)),
    })
}

/// `Doctrine\ORM\\Query\\Parameter`.
#[derive(Debug)]
struct ParameterObject(Parameter);

impl PhpObject for ParameterObject {
    fn class(&self) -> &'static str {
        "Doctrine\\ORM\\Query\\Parameter"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn call_method(&self, name: &str, _: &[Value]) -> Option<Outcome> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getname" => self.0.get_name().into(),
            "getvalue" => self.0.get_value().clone(),
            "gettype" => type_value(self.0.get_type()),
            "typewasspecified" => self.0.type_was_specified().into(),
            _ => return None,
        }))
    }
}

/// The collection of the parameters.
pub(crate) fn parameter_objects(parameters: &[Parameter]) -> Value {
    let objects = parameters
        .iter()
        .map(|parameter| Value::new_object(ParameterObject(parameter.clone())));
    collection::of(PhpArray::list(objects))
}

/// The parameters as `name => value` or as the objects of a collection.
pub(crate) fn parameters_of(values: &PhpArray) -> Outcome<Vec<Parameter>> {
    values
        .iter()
        .map(|(key, value)| {
            let object = value.as_object();
            if let Some(object) = object.and_then(|object| object.downcast_ref::<ParameterObject>())
            {
                return Ok(object.0.clone());
            }
            let name = parameter_name(&key.to_value())?;
            Ok(Parameter::new(name, value.clone(), None))
        })
        .collect()
}

impl QueryObject {
    /// The methods that give the query itself: whether `name` is one.
    fn change(&self, name: &str, arguments: &[Value]) -> Outcome<bool> {
        let query = &self.0;
        match name {
            "setparameter" => {
                let kind = parameter_type(&value(arguments, 2))?;
                let name = parameter_name(&value(arguments, 0))?;
                query.set_parameter(name, value(arguments, 1), kind);
            }
            "setparameters" => {
                query.set_parameters(parameters_of(&array(arguments, 0))?);
            }
            "setfirstresult" => {
                query.set_first_result(optional_int(arguments, 0).unwrap_or(0));
            }
            "setmaxresults" => {
                query.set_max_results(optional_int(arguments, 0));
            }
            "sethint" => {
                query.set_hint(&text(arguments, 0)?, Hint::Value(value(arguments, 1)));
            }
            "setdql" => {
                query.set_dql(&text(arguments, 0)?);
            }
            "sethydrationmode" => {
                query.set_hydration_mode(optional_mode(arguments, 0)?.unwrap_or(1));
            }
            "usequerycache" => {
                query.use_query_cache(value(arguments, 0).is_truthy());
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let query = &self.0;
        let mode = || optional_mode(arguments, 0);
        Ok(Some(match name {
            "getresult" => run_now(query.get_result(mode()?.unwrap_or(1)))?,
            "getarrayresult" => run_now(query.get_array_result())?,
            "getscalarresult" => run_now(query.get_scalar_result())?,
            "getsinglecolumnresult" => run_now(query.get_single_column_result())?,
            "getoneornullresult" => run_now(query.get_one_or_null_result(mode()?))?,
            "getsingleresult" => run_now(query.get_single_result(mode()?))?,
            "getsinglescalarresult" => run_now(query.get_single_scalar_result())?,
            "execute" => {
                let parameters = array(arguments, 0);
                run_now(query.execute(Some(&parameters), optional_mode(arguments, 1)?))?
            }
            // PHP gives a generator; here, all the rows are read at once.
            "toiterable" => {
                let parameters = array(arguments, 0);
                let mode = optional_mode(arguments, 1)?.unwrap_or(1);
                Value::Array(run_now(query.to_iterable_array(Some(&parameters), mode))?)
            }
            "getsql" => query.get_single_sql()?.as_str().into(),
            "getdql" => query
                .get_dql()
                .map_or(Value::Null, |dql| dql.as_str().into()),
            "getfirstresult" => query.get_first_result().into(),
            "getparameters" => parameter_objects(&query.get_parameters()),
            "getmaxresults" => query.get_max_results().map_or(Value::Null, Value::from),
            _ => return Ok(None),
        }))
    }
}

impl PhpObject for QueryObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class.eq_ignore_ascii_case(CLASS)
            || class.eq_ignore_ascii_case("Doctrine\\ORM\\AbstractQuery")
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}

/// The query of a PHP value.
pub(crate) fn query_of(value: &Value) -> Option<&Query> {
    let object = value.as_object()?.downcast_ref::<QueryObject>()?;
    Some(&object.0)
}

/// Gives the methods that return `$this`, which [`PhpObject::call_method`]
/// cannot give, and `clone`.
pub(crate) fn declare() {
    crate::add_methods(
        CLASS,
        &[
            ("setParameter", |this, arguments| {
                changed(this, "setparameter", arguments)
            }),
            ("setParameters", |this, arguments| {
                changed(this, "setparameters", arguments)
            }),
            ("setFirstResult", |this, arguments| {
                changed(this, "setfirstresult", arguments)
            }),
            ("setMaxResults", |this, arguments| {
                changed(this, "setmaxresults", arguments)
            }),
            ("setHint", |this, arguments| {
                changed(this, "sethint", arguments)
            }),
            ("setDQL", |this, arguments| {
                changed(this, "setdql", arguments)
            }),
            ("setHydrationMode", |this, arguments| {
                changed(this, "sethydrationmode", arguments)
            }),
            ("useQueryCache", |this, arguments| {
                changed(this, "usequerycache", arguments)
            }),
        ],
    );
    // `new Query($entityManager)`
    register_constructor(CLASS, |arguments| {
        let manager = arguments.first().and_then(|manager| manager.as_object());
        let manager =
            manager.ok_or_else(|| Thrown::new("TypeError", "A query needs its manager", 0))?;
        Ok(object_of(manager_of(manager)?.create_query("")))
    });
    php::register_cloner(CLASS, |value| {
        query_of(value).map(|query| object_of(query.clone_query()))
    });
}

fn changed(
    this: &php2rs_compatibility_tools::value::Object,
    name: &str,
    arguments: &[Value],
) -> Outcome {
    if let Some(query) = this.downcast_ref::<QueryObject>() {
        query.change(name, arguments)?;
    }
    Ok(Value::Object(std::sync::Arc::clone(this)))
}
