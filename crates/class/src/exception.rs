//! The exceptions: a PHP class below `Exception` that the shop declares is
//! an object with its own properties and methods, and one that a port throws
//! is the object [`Caught`].

use std::collections::HashMap;
use std::sync::{Arc, Once, PoisonError, RwLock};

use php2rs_compatibility_tools::value::object::is_instance;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value, ops};
use php2rs_doctrine_orm::object::{method, register_method};
use php2rs_doctrine_persistence::php_reflection::{self, ClassInfo};

use crate::Php as _;
use crate::class::Class;

/// The classes of PHP that an exception can extend, each after its parent.
const NATIVE: &[(&str, &str)] = &[
    ("Exception", ""),
    ("LogicException", "Exception"),
    ("BadFunctionCallException", "LogicException"),
    ("BadMethodCallException", "BadFunctionCallException"),
    ("DomainException", "LogicException"),
    ("InvalidArgumentException", "LogicException"),
    ("LengthException", "LogicException"),
    ("OutOfRangeException", "LogicException"),
    ("RuntimeException", "Exception"),
    ("OutOfBoundsException", "RuntimeException"),
    ("OverflowException", "RuntimeException"),
    ("RangeException", "RuntimeException"),
    ("UnderflowException", "RuntimeException"),
    ("UnexpectedValueException", "RuntimeException"),
];

/// A Rust program does not know the file and the line, so they are empty.
const PROPERTIES: [(&str, &str); 5] = [
    ("getMessage", "message"),
    ("getCode", "code"),
    ("getPrevious", "previous"),
    ("getFile", "file"),
    ("getLine", "line"),
];

/// Whether `class` is one of PHP's own exceptions.
pub fn is_native(class: &str) -> bool {
    NATIVE.iter().any(|(name, _)| *name == class)
}

/// The class with the properties that it has from `Exception`.
pub fn with_properties(class: Class) -> Class {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(declare);
    class
        .property("protected $message = ''")
        .property("protected $code = 0")
        .property("protected string $file = ''")
        .property("protected int $line = 0")
        .property("private $previous = null")
}

fn declare() {
    for (name, parent) in NATIVE {
        let info = ClassInfo::class(*name);
        // One that the table has already stays as it is.
        php_reflection::register_class(if parent.is_empty() {
            info.implements("Throwable")
        } else {
            info.extends(*parent)
        });
    }
    for (getter, property) in PROPERTIES {
        let body = method(move |this, _| match this.downcast_ref::<Caught>() {
            Some(caught) => caught.call_method(getter, &[]).unwrap_or(Ok(Value::Null)),
            None => Value::Object(Arc::clone(this)).get(property),
        });
        register_method("Exception", getter, body);
    }
    let constructor = method(|this, call| {
        let this = Value::Object(Arc::clone(this));
        for ((_, property), value) in PROPERTIES.iter().zip(call.arguments) {
            this.set(property, value.clone())?;
        }
        Ok(Value::Null)
    });
    register_method("Exception", "__construct", constructor);
}

/// An exception that a port threw, which has no PHP object.
#[derive(Debug)]
pub struct Caught(Thrown);

/// The classes and interfaces above the exceptions of the libraries.
static ABOVE: RwLock<Option<HashMap<String, Vec<String>>>> = RwLock::new(None);

/// Keeps the classes and interfaces above each exception of the libraries.
pub fn register_exceptions(above: HashMap<String, Vec<String>>) {
    *ABOVE.write().unwrap_or_else(PoisonError::into_inner) = Some(above);
}

/// Whether the exception `class` of a library is a `parent`; `None` for an
/// exception that is not known.
fn is_below(class: &str, parent: &str) -> Option<bool> {
    let above = ABOVE.read().unwrap_or_else(PoisonError::into_inner);
    let above = above.as_ref()?.get(class)?;
    Some(above.iter().any(|known| known.eq_ignore_ascii_case(parent)))
}

/// The object of `thrown`.
pub fn caught(thrown: Thrown) -> Value {
    match thrown.object.clone() {
        Some(object) => Value::Object(object),
        None => Value::new_object(Caught(thrown)),
    }
}

/// What `throw $exception` throws.
pub fn thrown(exception: &Value) -> Thrown {
    match exception.as_object() {
        Some(object) => object.downcast_ref::<Caught>().map_or_else(
            || Thrown::from_object(Object::clone(object)),
            |caught| caught.0.clone(),
        ),
        None => Thrown::new("Error", "Can only throw objects", 0),
    }
}

/// Whether the two values are the same exception. An exception of a class that
/// has no object in Rust is compared by its contents.
pub fn is_same_exception(one: &Value, other: &Value) -> bool {
    fn contents(exception: &Value) -> Option<&Thrown> {
        let caught = exception.as_object()?.downcast_ref::<Caught>()?;
        Some(&caught.0)
    }
    match (contents(one), contents(other)) {
        (Some(one), Some(other)) => {
            one.class == other.class
                && one.message == other.message
                && one.get_code() == other.get_code()
                && one.previous.is_some() == other.previous.is_some()
        }
        _ => crate::same(one, other),
    }
}

/// `exception` with `first` as the exception before all the others. PHP
/// libraries do it with a reflection of the private property.
pub fn with_first_exception(exception: &Value, first: &Value) -> Result<Value, Thrown> {
    let previous = match exception.call("getPrevious", &[])? {
        Value::Null => first.clone(),
        previous => with_first_exception(&previous, first)?,
    };
    let caught_one = exception
        .as_object()
        .and_then(|object| object.downcast_ref::<Caught>());
    if let Some(Caught(contents)) = caught_one {
        let mut contents = contents.clone();
        contents.previous = Some(Box::new(thrown(&previous)));
        return Ok(caught(contents));
    }
    exception.set("previous", previous)?;
    Ok(exception.clone())
}

/// `$thrown instanceof $class`.
pub fn is_a(thrown: &Thrown, class: &str) -> bool {
    if thrown.class.eq_ignore_ascii_case(class) || class == "Throwable" {
        return true;
    }
    if let Some(object) = &thrown.object {
        return is_instance(&**object, class);
    }
    if php_reflection::class_info(&thrown.class).is_some() {
        return php_reflection::is_a(&thrown.class, class);
    }
    // `Exception` is also above a class of a port that no table knows.
    is_below(&thrown.class, class).unwrap_or(class == "Exception")
}

impl PhpObject for Caught {
    fn class(&self) -> &str {
        &self.0.class
    }

    fn properties(&self) -> PhpArray {
        self.0.properties.clone()
    }

    fn instance_of(&self, class: &str) -> bool {
        is_a(&self.0, class)
    }

    fn methods(&self) -> Vec<String> {
        PROPERTIES
            .iter()
            .map(|(name, _)| (*name).to_owned())
            .collect()
    }

    fn call_method(&self, name: &str, _: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "getmessage" => self.0.message.clone().into(),
            "getcode" => self.0.get_code(),
            "getfile" | "gettraceasstring" => "".into(),
            "getline" => 0.into(),
            "getprevious" => self
                .0
                .previous
                .as_ref()
                .map_or(Value::Null, |previous| caught((**previous).clone())),
            _ => return None,
        }))
    }
}

/// `new $class(...$arguments)` of an exception that the shop does not
/// declare: a message, a code and the exception before it.
pub fn plain(class: &str, arguments: &[&Value]) -> Result<Thrown, Thrown> {
    let message = arguments.first().map_or_else(
        || Ok(Value::from("")),
        |message| ops::to_string(message).map(Value::from),
    )?;
    let code = arguments.get(1).map_or(0, |code| ops::to_int(code));
    let mut made = Thrown::new(class, message.to_php_string().unwrap_or_default(), code);
    made.previous = arguments
        .get(2)
        .filter(|previous| !previous.is_null())
        .map(|previous| Box::new(thrown(previous)));
    Ok(made)
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::{construct, php};

    /// A class of PHP keeps what it gets, also after a class of the shop
    /// that extends it is known.
    #[rstest]
    #[case::message("getMessage", Value::from("the text"))]
    #[case::code("getCode", Value::Int(7))]
    fn keeps_its_arguments(#[case] getter: &str, #[case] expected: Value) {
        Class::new("Test\\OwnException")
            .extends("RuntimeException")
            .register();
        let arguments = [&Value::from("the text"), &Value::Int(7)];
        let thrown = php::exception("RuntimeException", &arguments).unwrap();
        let made = construct("RuntimeException", &arguments).unwrap();
        let given = [caught(thrown), made].map(|object| object.call(getter, &[]).unwrap());
        assert_eq!(given, [expected.clone(), expected]);
    }
}
