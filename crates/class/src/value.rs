//! What PHP code does with a value: properties, calls and elements.

use php2rs_compatibility_tools::value::compare::loose_equals;
use php2rs_compatibility_tools::value::iteration::{Foreach, Keys, foreach};
use php2rs_compatibility_tools::value::object::{EnumCase, is_instance};
use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value, ops};
use php2rs_doctrine_orm::object::{Call, EntityObject, find_method, invoke};
use php2rs_doctrine_persistence::php_reflection;
use symfony_dependency_injection::exception::to_thrown;
use symfony_dependency_injection::service_object::{initialize_lazy_object, is_lazy_object};

use crate::{Outcome, exception, mode, native, php, property_types};

fn error(message: String) -> Thrown {
    Thrown::new("Error", message, 0)
}

/// A PHP value in the code of a method.
pub trait Php {
    /// `$this->$name`.
    fn get(&self, name: &str) -> Outcome;

    /// `$this->$name = $value`.
    fn set(&self, name: &str, value: impl Into<Value>) -> Outcome<()>;

    /// `$this->$name[$a][$b] = $value`; `None` in the path is `[]`.
    fn assign_item(&self, name: &str, path: &[Option<Value>], value: Value) -> Outcome<()>;

    /// `unset($this->$name[$key])`.
    fn unset_item(&self, name: &str, key: &Value) -> Outcome<()>;

    /// `$this->$method(...$arguments)`.
    fn call(&self, method: &str, arguments: &[&Value]) -> Outcome;

    /// `parent::$method(...$arguments)`, where `$parent` is the parent of the
    /// class that has the code.
    fn call_of(&self, parent: &str, method: &str, arguments: &[&Value]) -> Outcome;

    /// `$this($arguments)`.
    fn run(&self, arguments: &[&Value]) -> Outcome;

    /// `$this[$key]`; `null` when there is no such element.
    fn item(&self, key: &Value) -> Outcome;

    /// `isset($this[$key])`.
    fn has_item(&self, key: &Value) -> Outcome<bool>;

    /// `$this instanceof $class`.
    fn is_a(&self, class: &str) -> bool;

    /// The elements that `foreach` gives.
    fn pairs(&self) -> Outcome<Vec<(Value, Value)>>;

    /// `(string) $this`.
    fn text(&self) -> Outcome<String>;

    /// `(int) $this`.
    fn int(&self) -> i64;
}

/// The error for a property that the class does not have. PHP only warns, and
/// adds the property to the object.
fn no_property(class: &str, name: &str) -> Thrown {
    error(format!("Cannot create dynamic property {class}::${name}"))
}

/// The byte of `$text[$key]`; `None` when it is not there. A negative key
/// counts from the end.
fn string_offset<'t>(text: &'t [u8], key: &Value) -> Option<&'t [u8]> {
    let Key::Int(key) = Key::from_value(key)? else {
        return None;
    };
    let length = i64::try_from(text.len()).ok()?;
    let start = usize::try_from(if key < 0 { key + length } else { key }).ok()?;
    text.get(start..start.checked_add(1)?)
}

/// The object behind a lazy service, which is made now; `None` for each
/// other value.
fn behind_lazy(value: &Value) -> Outcome<Option<Value>> {
    if !is_lazy_object(value) {
        return Ok(None);
    }
    initialize_lazy_object(value).map(Some).map_err(to_thrown)
}

/// `$this->$name` before PHP puts an item in it: a typed property without a
/// value is `null` then, and becomes an array.
fn property_to_change(value: &Value, name: &str) -> Outcome {
    if let Some(instance) = behind_lazy(value)? {
        return property_to_change(&instance, name);
    }
    if let Some(object) = value.as_object()
        && let Some(entity) = object.downcast_ref::<EntityObject>()
    {
        return Ok(entity.read(name)?.unwrap_or(Value::Null));
    }
    value.get(name)
}

impl Php for Value {
    fn get(&self, name: &str) -> Outcome {
        if let Some(instance) = behind_lazy(self)? {
            return instance.get(name);
        }
        let Some(object) = self.as_object() else {
            return Ok(Self::Null);
        };
        let Some(entity) = object.downcast_ref::<EntityObject>() else {
            return Ok(object.try_property(name.as_bytes())?.unwrap_or(Self::Null));
        };
        entity.read(name)?.ok_or_else(|| {
            error(format!(
                "Typed property {}::${name} must not be accessed before initialization",
                object.class()
            ))
        })
    }

    fn set(&self, name: &str, value: impl Into<Self>) -> Outcome<()> {
        if let Some(instance) = behind_lazy(self)? {
            return instance.set(name, value);
        }
        let object = self
            .as_object()
            .ok_or_else(|| error(format!("Attempt to assign property \"{name}\" on null")))?;
        match object.downcast_ref::<EntityObject>() {
            Some(entity) => {
                let value = property_types::check(object.class(), name, value.into())?;
                if entity.assign(name, value)? {
                    return Ok(());
                }
                Err(no_property(object.class(), name))
            }
            None => object
                .set_property(name.as_bytes(), value.into())
                .unwrap_or_else(|| Err(no_property(object.class(), name))),
        }
    }

    fn assign_item(&self, name: &str, path: &[Option<Self>], value: Self) -> Outcome<()> {
        let mut items = property_to_change(self, name)?;
        crate::php::assign(&mut items, path, value)?;
        self.set(name, items)
    }

    fn unset_item(&self, name: &str, key: &Self) -> Outcome<()> {
        let mut items = self.get(name)?;
        crate::php::unset(&mut items, key)?;
        self.set(name, items)
    }

    fn call(&self, method: &str, arguments: &[&Self]) -> Outcome {
        if let Some(instance) = behind_lazy(self)? {
            return instance.call(method, arguments);
        }
        let object = self.as_object().ok_or_else(|| {
            error(format!(
                "Call to a member function {method}() on {}",
                self.debug_type()
            ))
        })?;
        let arguments = owned(arguments);
        // An object of a port can have the name of a class that an
        // application's class extends, and has its own methods.
        if object.downcast_ref::<EntityObject>().is_none()
            && let Some(given) = object.call_method(method, &arguments)
        {
            return given;
        }
        mode::call(|| invoke(object, method, Call::with(&arguments)))
    }

    fn call_of(&self, parent: &str, method: &str, arguments: &[&Value]) -> Outcome {
        let body = find_method(parent, method)
            .ok_or_else(|| error(format!("Call to undefined method {parent}::{method}()")))?;
        match self.as_object() {
            Some(object) => mode::call(|| body(object, Call::with(&owned(arguments)))),
            None => Err(error("Using $this when not in object context".to_owned())),
        }
    }

    fn run(&self, arguments: &[&Value]) -> Outcome {
        // `[$object, 'method']` and `['Class', 'method']`.
        if let Self::Array(callable) = self {
            let mut parts = callable.values();
            if let (Some(target), Some(method)) = (parts.next(), parts.next()) {
                let method = method.text()?;
                return match target {
                    Self::Object(_) => target.call(&method, arguments),
                    class => crate::call_static(&class.text()?, &method, arguments),
                };
            }
        }
        if let Self::String(_) = self {
            return php::call_by_name(&self.text()?, arguments);
        }
        self.call("__invoke", arguments)
    }

    fn item(&self, key: &Value) -> Outcome {
        match self {
            Self::Array(array) => Ok(Key::from_value(key)
                .and_then(|key| array.get(&key).cloned())
                .unwrap_or(Self::Null)),
            Self::Object(object) => object.offset_get(key).unwrap_or_else(|| {
                Err(error(format!(
                    "Cannot use object of type {} as array",
                    object.class()
                )))
            }),
            // PHP gives an empty text (and a warning) after the end.
            Self::String(text) => Ok(Self::String(
                string_offset(text.as_bytes(), key)
                    .unwrap_or_default()
                    .into(),
            )),
            _ => Ok(Self::Null),
        }
    }

    fn has_item(&self, key: &Value) -> Outcome<bool> {
        match self {
            Self::Object(object) => {
                let exists = object.offset_exists(key).unwrap_or(Ok(false))?;
                // PHP calls only an own `offsetExists()` of a child class of `ArrayObject`:
                // without it, an element that is null is not set.
                if exists && crate::array_object::has_own_offset_exists(&**object) == Some(false) {
                    return self.item(key).map(|value| !value.is_null());
                }
                Ok(exists)
            }
            Self::String(text) => Ok(string_offset(text.as_bytes(), key).is_some()),
            _ => self.item(key).map(|value| !value.is_null()),
        }
    }

    fn is_a(&self, class: &str) -> bool {
        self.as_object()
            .is_some_and(|object| is_instance(&**object, class))
    }

    fn pairs(&self) -> Outcome<Vec<(Value, Value)>> {
        match self {
            Self::Array(array) => Ok(pairs(array)),
            Self::Object(object) => match foreach(&**object, Keys::With) {
                Some(elements) => collect(elements?),
                None => Ok(pairs(&object.public_properties())),
            },
            _ => Ok(Vec::new()),
        }
    }

    fn text(&self) -> Outcome<String> {
        ops::to_string(self).map(|text| text.to_string_lossy().into_owned())
    }

    fn int(&self) -> i64 {
        ops::to_int(self)
    }
}

fn pairs(array: &PhpArray) -> Vec<(Value, Value)> {
    array
        .iter()
        .map(|(key, value)| (key.clone().into(), value.clone()))
        .collect()
}

fn collect(elements: Foreach) -> Outcome<Vec<(Value, Value)>> {
    elements.collect()
}

pub(crate) fn owned(arguments: &[&Value]) -> Vec<Value> {
    arguments.iter().map(|&value| value.clone()).collect()
}

/// `new $class(...$arguments)`.
pub fn construct(class: &str, arguments: &[&Value]) -> Outcome {
    if let Some(object) = native::construct(class, arguments) {
        return Ok(object);
    }
    if let Some(made) = crate::constructors::construct(class, arguments) {
        return made;
    }
    if let Some(date) = crate::php::construct_date(class, arguments) {
        return date;
    }
    if exception::is_native(class) {
        return exception::plain(class, arguments).map(exception::caught);
    }
    if !is_declared(class)
        && let Some(made) = crate::service::construct(class, &owned(arguments))
    {
        return made;
    }
    construct_object(class, &owned(arguments)).map(Value::Object)
}

/// Whether the class is one of this crate or an entity.
fn is_declared(class: &str) -> bool {
    php_reflection::class_info(class).is_some()
}

pub(crate) fn construct_object(class: &str, arguments: &[Value]) -> Outcome<Object> {
    php2rs_doctrine_orm::object::construct(class, arguments)
}

/// `$class::$name`: a case of an enum without backing values.
#[expect(clippy::unnecessary_wraps, reason = "used as the other expressions")]
pub fn enum_case(class: &str, name: &str) -> Outcome {
    Ok(Value::Object(EnumCase::new(class, name, None).object()))
}

/// `$class::$method(...$arguments)`.
pub fn call_static(class: &str, method: &str, arguments: &[&Value]) -> Outcome {
    if let Some(body) = native::static_method(class, method) {
        return body(arguments);
    }
    let body = find_method(class, method)
        .ok_or_else(|| error(format!("Call to undefined method {class}::{method}()")))?;
    let class =
        EntityObject::object(class).ok_or_else(|| error(format!("Class \"{class}\" not found")))?;
    mode::call(|| body(&class, Call::with(&owned(arguments))))
}

/// `$a === $b`.
pub fn same(a: &Value, b: &Value) -> bool {
    a.identical(b)
}

/// `$a == $b`.
pub fn loose(a: &Value, b: &Value) -> bool {
    loose_equals(a, b)
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::php_array;
    use php2rs_compatibility_tools::value::Value;
    use rstest::rstest;

    use crate::{Class, Php, construct, php};

    #[rstest]
    fn a_text_has_elements_as_in_php(#[values(0, 1, 2, 3, 4, 5, 6, 7)] case: i64) {
        let recorded: Value = include_str!("../tests/data/string_offsets.json").into();
        let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
        let case = recorded.item(&case.into()).unwrap();
        let part = |index: i64| case.item(&index.into()).unwrap();
        let (text, key) = (part(0), part(1));

        let found = (
            text.item(&key).unwrap(),
            text.has_item(&key).unwrap().into(),
        );

        assert_eq!(found, (part(2), part(3)));
    }

    #[test]
    fn a_collection_is_made_by_its_class_name() {
        let elements = Value::from(php_array!["a", "b"]);

        let made = construct(r"Doctrine\Common\Collections\ArrayCollection", &[&elements]).unwrap();

        assert_eq!(made.call("toArray", &[]).unwrap(), elements);
    }

    /// PHP adds the property and warns. Here the value would be lost, so the
    /// code must declare the property.
    #[test]
    fn an_unknown_property_is_an_error() {
        Class::new("App\\WithOneProperty")
            .property("public $known")
            .register();
        let object = construct("App\\WithOneProperty", &[]).unwrap();

        object.set("known", 1).unwrap();
        let error = object.set("unknown", 1).unwrap_err();

        assert_eq!(
            error.message,
            "Cannot create dynamic property App\\WithOneProperty::$unknown"
        );
    }

    /// PHP makes an array of a typed property that has no value yet.
    #[rstest]
    #[case::typed("list", &[Some("x"), Some("y")], r#"{"x":{"y":1}}"#)]
    #[case::nullable("maybe", &[None], "[1]")]
    #[case::union("either", &[Some("k")], r#"{"k":1}"#)]
    fn an_item_goes_into_a_property_without_a_value(
        #[case] property: &str,
        #[case] path: &[Option<&str>],
        #[case] expected: &str,
    ) {
        Class::new("App\\WithoutValues")
            .property("public array $list")
            .property("public ?array $maybe")
            .property("public array|string $either")
            .register();
        let object = construct("App\\WithoutValues", &[]).unwrap();
        let path: Vec<Option<Value>> = path.iter().map(|key| key.map(Value::from)).collect();

        object.assign_item(property, &path, 1.into()).unwrap();

        let found = php::json_encode(&[&object.get(property).unwrap()]).unwrap();
        assert_eq!(found, expected.into());
    }
}
