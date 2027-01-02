//! The objects of the Doctrine ORM with the methods that PHP code calls.
//!
//! The ORM has typed Rust methods. The repositories, listeners and services
//! of a shop are classes of the crate `php_class`, which call a method by its
//! name on a [`Value`]. This crate gives such methods to the entity manager,
//! its unit of work, the metadata of a class, a query builder, a query, the
//! expressions and the connection. An application can extend the repository
//! class of each entity, as in PHP.
//!
//! Upstream: none

mod arguments;
mod configuration;
mod connection;
mod criteria;
mod expr;
mod load_metadata;
pub mod manager;
mod mapping;
pub mod metadata;
mod metadata_builder;
pub mod paginator;
mod platform;
mod query;
pub mod query_builder;
mod repository;
mod schema;
mod unit_of_work;

use php_class::Outcome;
use php2rs_compatibility_tools::value::{Object, Value};
use php2rs_doctrine_orm::object::{method, register_method};

/// Declares the classes. They must be there before a class that extends
/// `Doctrine\ORM\EntityRepository`.
pub fn declare() {
    manager::declare();
    criteria::declare();
    unit_of_work::declare();
    query_builder::declare();
    expr::declare();
    paginator::declare();
    repository::declare();
    metadata::declare();
    metadata_builder::declare();
    load_metadata::declare();
    schema::declare();
}

/// The body of a method: `$this` and the arguments.
type Body = fn(&Object, &[Value]) -> Outcome;

/// Gives the class `class` of the ORM its methods.
fn add_methods(class: &str, methods: &[(&str, Body)]) {
    for &(name, body) in methods {
        register_method(
            class,
            name,
            method(move |this, call| body(this, call.arguments)),
        );
    }
}
