//! Gives the classes of the shop to a service container.

use std::sync::{Mutex, MutexGuard, PoisonError};

use php2rs_compatibility_tools::value::reflection::ParameterKind;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_dependency_injection::exception::from_thrown;

use crate::construct;
use crate::signature::Signature;

/// A parameter of a constructor: its name and its default value.
type Parameter = (String, Value);

/// The classes that are registered, with the parameters of the constructor.
static CLASSES: Mutex<Vec<(String, Vec<Parameter>)>> = Mutex::new(Vec::new());

fn classes() -> MutexGuard<'static, Vec<(String, Vec<Parameter>)>> {
    CLASSES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Keeps the class `name`, whose constructor has `signature`.
pub(crate) fn add(name: &str, signature: Option<&Signature>) {
    let parameters = signature.map_or_else(Vec::new, |signature| {
        signature
            .0
            .parameters
            .iter()
            .filter(|parameter| parameter.kind != ParameterKind::Variadic)
            .map(|parameter| {
                let default = parameter.default.clone().unwrap_or(Value::Null);
                (parameter.name.clone(), default)
            })
            .collect()
    });
    classes().push((name.to_owned(), parameters));
}

/// Gives the classes of `registry` that are registered here their
/// constructors.
pub fn register_classes(registry: &mut ClassRegistry) {
    let mut made = ClassRegistry::new();
    for (name, parameters) in classes().iter() {
        let class = name.clone();
        let parameters = parameters.clone();
        made.add_class(ClassMetadata::class(name).with_constructor(move |given| {
            let arguments = arguments(&parameters, given);
            construct(&class, &arguments.iter().collect::<Vec<_>>())
                .map_err(|thrown| from_thrown(&thrown.class, &thrown.message.to_string_lossy()))
        }));
    }
    registry.adopt_implementations(&made);
}

/// The arguments of a definition, by position or by name, as the
/// constructor gets them.
fn arguments(parameters: &[Parameter], given: &PhpArray) -> Vec<Value> {
    let mut arguments = Vec::new();
    for (index, (name, default)) in parameters.iter().enumerate() {
        let position = i64::try_from(index).unwrap_or(i64::MAX);
        let value = given
            .get(&Key::Int(position))
            .or_else(|| given.get(&Key::from(name.as_str())));
        arguments.push(value.unwrap_or(default).clone());
    }
    // The constructor tells which argument a wrong definition does not have.
    if given.len() < arguments.len() && parameters.iter().all(|(_, default)| default.is_null()) {
        let is_named = given.iter().any(|(key, _)| matches!(key, Key::Str(_)));
        if !is_named {
            arguments.truncate(given.len());
        }
    }
    let rest = given
        .iter()
        .filter(|(key, _)| matches!(key, Key::Int(index) if usize::try_from(*index).is_ok_and(|index| index >= parameters.len())));
    arguments.extend(rest.map(|(_, value)| value.clone()));
    arguments
}
