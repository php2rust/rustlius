//! Constructors of the classes of libraries that are not declared with
//! [`crate::Class`]. The crate that has such a class registers them.
//!
//! Upstream: none

use std::collections::BTreeMap;
use std::sync::{PoisonError, RwLock};

use php2rs_compatibility_tools::value::Value;

use crate::{Outcome, reflection};

/// What `new` of a class of a library gives.
pub type Constructor = fn(&[&Value]) -> Outcome;

static CONSTRUCTORS: RwLock<BTreeMap<&str, Constructor>> = RwLock::new(BTreeMap::new());

/// Gives the constructor of a class of a library.
pub fn register_constructor(class: &'static str, constructor: Constructor) {
    CONSTRUCTORS
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(class, constructor);
}

/// `new $class(...$arguments)` of a registered class or of a reflection
/// class.
pub(crate) fn construct(class: &str, arguments: &[&Value]) -> Option<Outcome> {
    if let Some(made) = reflection::construct(class, arguments) {
        return Some(made);
    }
    let constructor = CONSTRUCTORS
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(class)
        .copied()?;
    Some(constructor(arguments))
}
