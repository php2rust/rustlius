//! The pages of a query.
//!
//! Upstream: doctrine/orm src/Tools/Pagination/Paginator.php

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use php_class::{Outcome, Php as _, register_constructor};
use php2rs_compatibility_tools::value::object::ArrayIterator;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_orm::tools::pagination::{Paginator, PaginatorQuery};

use crate::{query, query_builder};

/// A paginator. The query is the object that the code gave, so that a later
/// change of that object counts.
#[derive(Debug)]
struct PaginatorObject {
    query: Value,
    fetch_join_collection: bool,
    use_output_walkers: Mutex<Option<bool>>,
    count: Mutex<Option<Value>>,
}

/// `new Paginator($query, $fetchJoinCollection)` with
/// `setUseOutputWalkers($useOutputWalkers)`.
pub fn paginate(
    value: &Value,
    fetch_join_collection: bool,
    use_output_walkers: Option<bool>,
) -> Outcome {
    let query = match query_builder::builder_of(value) {
        Some(builder) => query::object_of(builder?.get_query()?),
        None => value.clone(),
    };
    Ok(Value::new_object(PaginatorObject {
        query,
        fetch_join_collection,
        use_output_walkers: Mutex::new(use_output_walkers),
        count: Mutex::default(),
    }))
}

/// Declares the constructor and the method that gives `$this`.
pub(crate) fn declare() {
    register_constructor(Paginator::CLASS, |arguments| {
        let query = arguments.first().copied().unwrap_or(&Value::Null);
        let fetch_join_collection = arguments.get(1).is_none_or(|fetch| fetch.is_truthy());
        paginate(query, fetch_join_collection, None)
    });
    crate::add_methods(
        Paginator::CLASS,
        &[("setUseOutputWalkers", |this, arguments| {
            if let Some(object) = this.downcast_ref::<PaginatorObject>() {
                let use_output_walkers = arguments.first().filter(|value| !value.is_null());
                *lock(&object.use_output_walkers) = use_output_walkers.map(Value::is_truthy);
            }
            Ok(Value::Object(Arc::clone(this)))
        })],
    );
}

/// The rows of a page: `getQuery()` with the offset and the length, then
/// `getIterator()`.
pub fn page(paginator: &Value, offset: i64, length: i64) -> Outcome {
    let query = paginator.call("getQuery", &[])?;
    query.call("setFirstResult", &[&offset.into()])?;
    query.call("setMaxResults", &[&length.into()])?;
    paginator.call("getIterator", &[])
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

impl PaginatorObject {
    fn make(&self) -> Outcome<Paginator> {
        let query = query::query_of(&self.query)
            .ok_or_else(|| Thrown::new("TypeError", "A paginator needs a query", 0))?;
        let query = PaginatorQuery::clone_query(query);
        let mut paginator = Paginator::new(query, self.fetch_join_collection);
        paginator.set_use_output_walkers(*lock(&self.use_output_walkers));
        Ok(paginator)
    }

    fn call(&self, name: &str) -> Outcome<Option<Value>> {
        Ok(Some(match name {
            "count" => {
                let known = lock(&self.count).clone();
                if let Some(count) = known {
                    count
                } else {
                    let count = Value::from(run_now(self.make()?.count())?);
                    *lock(&self.count) = Some(count.clone());
                    count
                }
            }
            "getiterator" => {
                let result = run_now(self.make()?.get_iterator())?;
                Value::new_object(ArrayIterator::new(result))
            }
            "getquery" => self.query.clone(),
            "getfetchjoincollection" => self.fetch_join_collection.into(),
            "getuseoutputwalkers" => {
                lock(&self.use_output_walkers).map_or(Value::Null, Value::from)
            }
            _ => return Ok(None),
        }))
    }
}

impl PhpObject for PaginatorObject {
    fn class(&self) -> &str {
        Paginator::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [
            Paginator::CLASS,
            "Countable",
            "IteratorAggregate",
            "Traversable",
        ]
        .iter()
        .any(|name| class.eq_ignore_ascii_case(name))
    }

    /// `foreach` uses `getIterator()`.
    fn traverse(&self) -> Option<Outcome<Vec<(Value, Value)>>> {
        let rows = self
            .make()
            .and_then(|paginator| run_now(paginator.get_iterator()));
        Some(rows.and_then(|rows| Value::from(rows).pairs()))
    }

    fn php_count(&self) -> Option<Outcome<i64>> {
        let count = self.call("count").transpose()?;
        Some(count.map(|count| count.int()))
    }

    fn call_method(&self, name: &str, _: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase()).transpose()
    }
}
