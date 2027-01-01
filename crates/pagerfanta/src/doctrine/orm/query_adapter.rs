//! `QueryAdapter`: the pages of a query.
//!
//! The adapter always uses `Paginator`. With ORM 3.7 and later PHP uses
//! `OffsetPaginator`, which makes the same queries.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Adapter/Doctrine/ORM/QueryAdapter.php

use orm_object::paginator;
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Doctrine\ORM\QueryAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Adapter\CountableAdapterInterface",
            r"Pagerfanta\Adapter\OffsetAdapterInterface",
        ])
        .property("private readonly object $paginator")
        .method(
            "__construct($query, bool $fetchJoinCollection = true, ?bool $useOutputWalkers = null)",
            constructor,
        )
        .method("getNbResults(): int", get_nb_results)
        .method("getSlice(int $offset, int $length): iterable", get_slice)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let walkers = (!args[2].is_null()).then(|| args[2].is_truthy());
    let paginator = paginator::paginate(&args[0], args[1].is_truthy(), walkers)?;
    this.set("paginator", paginator)?;
    Ok(Value::Null)
}

/// `getNbResults()`.
fn get_nb_results(this: &Value, _: &[Value]) -> Outcome {
    this.get("paginator")?.call("count", &[])
}

/// `getSlice()`.
fn get_slice(this: &Value, args: &[Value]) -> Outcome {
    paginator::page(
        &this.get("paginator")?,
        ops::to_int(&args[0]),
        ops::to_int(&args[1]),
    )
}
