//! Gives the classes of the shop to a service container.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use php2rs_compatibility_tools::value::reflection::ParameterKind;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry, MethodMetadata};
use symfony_dependency_injection::exception::{Error, to_thrown};

use crate::signature::Signature;
use crate::{Outcome, call_static, validation};

/// A parameter of a constructor: its name and its default value.
pub(crate) type Parameter = (String, Value);

/// A class that a container can use.
struct Known {
    name: String,
    /// The parameters of the constructor.
    constructor: Vec<Parameter>,
    /// The static methods, which can make a service.
    factories: Vec<(String, Vec<Parameter>)>,
}

static CLASSES: Mutex<Vec<Known>> = Mutex::new(Vec::new());

fn classes() -> MutexGuard<'static, Vec<Known>> {
    CLASSES.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The classes of the container, for `new` of a class of a library.
static CONTAINER_CLASSES: RwLock<Option<Arc<ClassRegistry>>> = RwLock::new(None);

/// Tells which classes of libraries the code of the shop can make.
pub fn use_container_classes(classes: Arc<ClassRegistry>) {
    *CONTAINER_CLASSES
        .write()
        .unwrap_or_else(PoisonError::into_inner) = Some(classes);
}

/// Makes an object from the arguments of `new`.
pub type Constructor = fn(&[Value]) -> Outcome;

/// The constructors of the classes of ports.
static CONSTRUCTORS: RwLock<BTreeMap<&str, Constructor>> = RwLock::new(BTreeMap::new());

/// Gives `new $class(...)` of a class that a port has only as a Rust type.
pub fn register_constructor(class: &'static str, constructor: Constructor) {
    CONSTRUCTORS
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(class, constructor);
}

/// `new $class(...$arguments)` of a class of a port, or of one that only
/// the container knows.
pub(crate) fn construct(class: &str, arguments: &[Value]) -> Option<Outcome> {
    if let Some(made) = validation::construct(class, arguments) {
        return Some(made);
    }
    let constructor = CONSTRUCTORS
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(class)
        .copied();
    if let Some(constructor) = constructor {
        return Some(constructor(arguments));
    }
    let classes = CONTAINER_CLASSES
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()?;
    let metadata = classes.class(class)?;
    let arguments = PhpArray::list(arguments.iter().cloned());
    let made = metadata.constructor.as_ref()?.call(&arguments);
    Some(made.map_err(to_thrown))
}

/// Keeps the class `name` with its constructor and its static methods.
pub(crate) fn add<'a>(
    name: &str,
    constructor: Option<&Signature>,
    factories: impl Iterator<Item = &'a Signature>,
) {
    classes().push(Known {
        name: name.to_owned(),
        constructor: constructor.map_or_else(Vec::new, parameters),
        factories: factories
            .map(|signature| (signature.0.name.clone(), parameters(signature)))
            .collect(),
    });
}

fn parameters(signature: &Signature) -> Vec<Parameter> {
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
}

/// Gives the classes of `registry` that are registered here their
/// constructors and static methods.
pub fn register_classes(registry: &mut ClassRegistry) {
    let mut made = ClassRegistry::new();
    for known in classes().iter() {
        let class = known.name.clone();
        let parameters = known.constructor.clone();
        let mut metadata = ClassMetadata::class(&known.name).with_constructor(move |given| {
            let arguments = arguments(&parameters, given);
            crate::construct(&class, &arguments.iter().collect::<Vec<_>>())
                .map_err(|thrown| Error::from_thrown(&thrown))
        });
        for (name, parameters) in &known.factories {
            let (class, method) = (known.name.clone(), name.clone());
            let parameters = parameters.clone();
            metadata = metadata.with_method(
                MethodMetadata::public(name)
                    .with_static(true)
                    .with_implementation(move |given| {
                        let arguments = arguments(&parameters, given);
                        call_static(&class, &method, &arguments.iter().collect::<Vec<_>>())
                            .map_err(|thrown| Error::from_thrown(&thrown))
                    }),
            );
        }
        made.add_class(metadata);
    }
    registry.adopt_implementations(&made);
}

/// `new $class(...$arguments)` with an array whose texts as keys are the
/// names of the parameters; the class declares its constructor itself.
pub fn construct_named(class: &str, arguments: &Value) -> Outcome {
    let empty = PhpArray::new();
    let given = arguments.as_array().unwrap_or(&empty);
    let parameters = classes()
        .iter()
        .find(|known| known.name == class)
        .map(|known| known.constructor.clone())
        .unwrap_or_default();
    let arguments = self::arguments(&parameters, given);
    crate::construct(class, &arguments.iter().collect::<Vec<_>>())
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
