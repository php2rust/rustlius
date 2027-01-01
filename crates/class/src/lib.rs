//! Declares a PHP class once. The Doctrine ORM, the forms, the validator and
//! the serializer each have their own table of classes; [`Class::register`]
//! fills all of them, so that an entity is declared as one list of PHP
//! signatures with the Rust bodies of the methods.
//!
//! An application extends a model with [`Class::extends`], as in PHP: a method
//! that it declares again replaces the one of the parent everywhere.
//!
//! Upstream: none

pub mod assert;
mod class;
pub mod collection;
pub mod intl;
pub mod php;
pub mod prelude;
mod property_types;
mod signature;
mod value;

pub use class::{Body, Class, body};
use php2rs_compatibility_tools::value::{Thrown, Value};
pub use signature::{Property, Signature};
pub use value::{Php, construct, loose, same};

/// What a PHP expression gives, or the exception that it throws.
pub type Outcome<T = Value> = Result<T, Thrown>;
