//! The pages of a query.
//!
//! Upstream: doctrine/orm src/Tools/Pagination/Paginator.php

use php_class::{Outcome, Php as _};
use php2rs_compatibility_tools::value::object::ArrayIterator;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_orm::tools::pagination::{Paginator, PaginatorQuery};

use crate::{query, query_builder};

#[derive(Debug)]
struct PaginatorObject(Paginator);

/// `new Paginator($query, $fetchJoinCollection)` with
/// `setUseOutputWalkers($useOutputWalkers)`.
pub fn paginate(
    value: &Value,
    fetch_join_collection: bool,
    use_output_walkers: Option<bool>,
) -> Outcome {
    let query = match query_builder::builder_of(value) {
        Some(builder) => builder?.get_query()?,
        None => PaginatorQuery::clone_query(
            query::query_of(value)
                .ok_or_else(|| Thrown::new("TypeError", "A paginator needs a query", 0))?,
        ),
    };
    let mut paginator = Paginator::new(query, fetch_join_collection);
    paginator.set_use_output_walkers(use_output_walkers);
    Ok(Value::new_object(PaginatorObject(paginator)))
}

/// The rows of a page: `getQuery()` with the offset and the length, then
/// `getIterator()`.
pub fn page(paginator: &Value, offset: i64, length: i64) -> Outcome {
    let object = paginator
        .as_object()
        .and_then(|object| object.downcast_ref::<PaginatorObject>())
        .ok_or_else(|| Thrown::new("TypeError", "This is not a paginator", 0))?;
    let query = object.0.get_query();
    query.set_first_result(offset);
    query.set_max_results(Some(length));
    paginator.call("getIterator", &[])
}

impl PaginatorObject {
    fn call(&self, name: &str) -> Outcome<Option<Value>> {
        let paginator = &self.0;
        Ok(Some(match name {
            "count" => run_now(paginator.count())?.into(),
            "getiterator" => {
                let result = run_now(paginator.get_iterator())?;
                Value::new_object(ArrayIterator::new(result))
            }
            "getfetchjoincollection" => paginator.get_fetch_join_collection().into(),
            "getuseoutputwalkers" => paginator
                .get_use_output_walkers()
                .map_or(Value::Null, Value::from),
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

    fn call_method(&self, name: &str, _: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase()).transpose()
    }
}
