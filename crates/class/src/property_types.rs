//! The types of the properties, which PHP checks when code sets a property.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use php2rs_compatibility_tools::value::reflection::types::{Scope, Type};
use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::{Outcome, Property, mode};

/// The type of a property, and the class that declares it.
#[derive(Clone)]
struct Declared {
    class: Arc<str>,
    kind: Type,
}

type Properties = HashMap<String, Declared>;

static CLASSES: LazyLock<RwLock<HashMap<String, Arc<Properties>>>> = LazyLock::new(RwLock::default);

fn find(class: &str) -> Option<Arc<Properties>> {
    let classes = CLASSES.read().unwrap_or_else(PoisonError::into_inner);
    classes.get(class).cloned()
}

/// Adds the properties of a class to those of its parent.
pub fn add(class: &str, parent: Option<&str>, properties: &[Property]) {
    let parent = parent.and_then(find);
    let mut all = parent.map_or_else(HashMap::new, |parent| (*parent).clone());
    let name = Arc::from(class);
    for property in properties {
        let kind = property.kind.as_deref().map(Type::parse);
        if let Some(Ok(kind)) = kind {
            let class = Arc::clone(&name);
            all.insert(property.name.clone(), Declared { class, kind });
        } else {
            all.remove(&property.name);
        }
    }
    let mut classes = CLASSES.write().unwrap_or_else(PoisonError::into_inner);
    classes.insert(class.to_owned(), Arc::new(all));
}

/// The value that a property gets when the code that runs sets it, or PHP's
/// `TypeError`.
pub fn check(class: &str, name: &str, value: Value) -> Outcome {
    let Some(properties) = find(class) else {
        return Ok(value);
    };
    let Some(declared) = properties.get(name) else {
        return Ok(value);
    };
    let scope = Scope {
        declaring_class: &declared.class,
        parent_class: None,
        called_class: class,
    };
    let passed = mode::pass(mode::is_strict(), &declared.kind, &value, scope);
    passed.map_err(|refused| {
        refused.unwrap_or_else(|_| {
            Thrown::new(
                "TypeError",
                format!(
                    "Cannot assign {} to property {}::${name} of type {}",
                    value.value_name(),
                    declared.class,
                    declared.kind.for_messages(scope),
                ),
                0,
            )
        })
    })
}
