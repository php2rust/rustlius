//! The constants of classes and interfaces. Rust code uses their values;
//! `constant()` of a template or of an expression needs their names, and
//! so does an application class that inherits them.
//!
//! Upstream: none

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use php2rs_compatibility_tools::value::Value;
use symfony_expression_language::application_constants;

/// The classes that inherit from each class, and the constants.
#[derive(Default)]
struct Classes {
    children: BTreeMap<String, Vec<String>>,
    /// The constants by class and name; `true` for a class's own one.
    constants: BTreeMap<String, BTreeMap<String, (Value, bool)>>,
}

static CLASSES: LazyLock<Mutex<Classes>> = LazyLock::new(Mutex::default);

impl Classes {
    /// Gives `class` and the classes that inherit from it a constant. A
    /// constant that a class declares itself stays.
    fn give(&mut self, class: &str, name: &str, value: &Value, is_own: bool) {
        let constants = self.constants.entry(class.to_owned()).or_default();
        if !is_own && constants.contains_key(name) {
            return;
        }
        constants.insert(name.to_owned(), (value.clone(), is_own));
        application_constants::define(|all| {
            all.define(format!("{class}::{name}"), value.clone());
        });
        for child in self.children.get(class).cloned().unwrap_or_default() {
            self.give(&child, name, value, false);
        }
    }
}

/// Declares `class` with the classes and the interfaces that it inherits
/// from and its own public constants. Each order of the calls is good.
pub fn declare(class: &str, parents: &[&str], constants: &[(&str, Value)]) {
    let mut classes = CLASSES.lock().unwrap_or_else(PoisonError::into_inner);
    for (name, value) in constants {
        classes.give(class, name, value, true);
    }
    for parent in parents {
        let children = classes.children.entry((*parent).to_owned()).or_default();
        children.push(class.to_owned());
        for (name, (value, _)) in classes.constants.get(*parent).cloned().unwrap_or_default() {
            classes.give(class, &name, &value, false);
        }
    }
}

/// `$class::$name`, also of a class that inherits it.
pub fn get(class: &str, name: &str) -> Option<Value> {
    let classes = CLASSES.lock().unwrap_or_else(PoisonError::into_inner);
    let (value, _) = classes.constants.get(class)?.get(name)?;
    Some(value.clone())
}
