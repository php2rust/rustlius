//! Declares a PHP class once. The Doctrine ORM, the forms, the validator and
//! the serializer each have their own table of classes; [`Class::register`]
//! fills all of them, so that an entity is declared as one list of PHP
//! signatures with the Rust bodies of the methods.
//!
//! An application extends a model with [`Class::extends`], as in PHP: a method
//! that it declares again replaces the one of the parent everywhere.
//!
//! Upstream: none

pub mod array_object;
pub mod assert;
pub mod attributes;
mod class;
pub mod collection;
pub mod constants;
mod constructors;
pub mod event;
mod exception;
mod functions;
pub mod intl;
mod mode;
mod native;
pub mod php;
pub mod prelude;
mod property_types;
pub mod reflection;
pub mod service;
mod signature;
pub mod unserialize;
mod validation;
mod value;
mod weak_map;

pub use class::{Body, Class, body, interface};
pub use constructors::register_constructor;
pub use exception::{is_same_exception, with_first_exception};
pub use native::register_static_method;
pub use php::Flow;
use php2rs_compatibility_tools::value::{Thrown, Value};
pub use signature::{Property, Signature};
pub use value::{Php, call_static, construct, enum_case, loose, same};

/// What a PHP expression gives, or the exception that it throws.
pub type Outcome<T = Value> = Result<T, Thrown>;
