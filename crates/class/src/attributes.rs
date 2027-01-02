//! The attributes of the classes, for the libraries that read them.
//!
//! Upstream: none

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use php2rs_compatibility_tools::value::Value;

/// An attribute of a class or of one of its members.
#[derive(Debug, Clone)]
pub struct Attribute {
    /// `""` for the class, `$name` for a property, `name` for a method and
    /// `name($parameter)` for a parameter.
    pub member: String,
    /// The class of the attribute: its name with the namespace when the
    /// program reads the attribute by reflection, else its short name.
    pub name: String,
    /// The arguments, by name or by position.
    pub arguments: BTreeMap<String, Value>,
}

impl Attribute {
    /// The argument `name`, which is the one at `position` without names.
    pub fn argument(&self, name: &str, position: usize) -> Option<&Value> {
        let by_name = self.arguments.get(name);
        by_name.or_else(|| self.arguments.get(&position.to_string()))
    }
}

/// A class with the attributes of its members and of its traits.
#[derive(Debug, Clone)]
pub struct AttributedClass {
    /// The name of the class.
    pub class: String,
    /// The name of its parent.
    pub parent: Option<String>,
    /// The attributes, without those of the parent.
    pub attributes: Vec<Attribute>,
}

static CLASSES: Mutex<Vec<AttributedClass>> = Mutex::new(Vec::new());

pub(crate) fn add(class: &str, parent: Option<&str>, attributes: &[Attribute]) {
    if !attributes.is_empty() {
        let mut classes = CLASSES.lock().unwrap_or_else(PoisonError::into_inner);
        classes.retain(|known| known.class != class);
        classes.push(AttributedClass {
            class: class.to_owned(),
            parent: parent.map(str::to_owned),
            attributes: attributes.to_vec(),
        });
    }
}

/// The classes with attributes, each after its parent.
pub fn attributed_classes() -> Vec<AttributedClass> {
    CLASSES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// The attributes of a member that the program reads by reflection.
pub(crate) fn attributes_of(class: &str, member: &str) -> Vec<Attribute> {
    let classes = CLASSES.lock().unwrap_or_else(PoisonError::into_inner);
    let known = classes
        .iter()
        .find(|known| known.class.eq_ignore_ascii_case(class));
    let attributes = known
        .into_iter()
        .flat_map(|class| &class.attributes)
        .filter(|attribute| attribute.name.contains('\\'))
        .filter(|attribute| attribute.member.eq_ignore_ascii_case(member));
    attributes.cloned().collect()
}
