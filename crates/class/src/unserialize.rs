//! Objects of the classes that are declared with [`crate::Class`], made by
//! `unserialize()`.
//!
//! Upstream: none

use std::sync::{Arc, PoisonError, RwLock};

use php2rs_compatibility_tools::value::serialize::{
    Classes, Instantiate, declare_class_in_two_steps,
};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::object::{EntityObject, find_method};
use symfony_type_info::class_table;

use crate::{Outcome, Php};

/// Lets `unserialize()` make objects of a class, without its constructor.
pub(crate) fn declare(class: &str) {
    declare_class_in_two_steps(class, instantiator(class), Arc::new(fill));
}

/// Adds classes to those that `unserialize()` knows.
pub type AddClasses = fn(&mut Classes);

static MORE_CLASSES: RwLock<Vec<AddClasses>> = RwLock::new(Vec::new());

/// Lets `unserialize()` make objects of the classes that `add` adds, such as
/// the tokens of the Security component.
pub fn register_classes(add: AddClasses) {
    let mut more = MORE_CLASSES.write().unwrap_or_else(PoisonError::into_inner);
    if !more.iter().any(|known| std::ptr::fn_addr_eq(*known, add)) {
        more.push(add);
    }
}

/// Each class of [`register_classes`].
pub(crate) fn add_registered(classes: &mut Classes) {
    let more = MORE_CLASSES.read().unwrap_or_else(PoisonError::into_inner);
    for add in more.clone() {
        add(classes);
    }
}

/// Lets `unserialize()` with a list of classes make objects of `class`, when
/// it is declared.
pub(crate) fn allow(classes: &mut Classes, class: &str) {
    let class = class.trim_start_matches('\\');
    if class_table::exists(class) {
        classes.allow_in_two_steps(class, instantiator(class), Arc::new(fill));
    } else {
        classes.allow(class);
    }
}

/// An object of `class` without its constructor.
fn instantiator(class: &str) -> Instantiate {
    let class = class.to_owned();
    Arc::new(move || {
        let not_found = || Thrown::new("Error", format!("Class \"{class}\" not found"), 0);
        EntityObject::object(&class).ok_or_else(not_found)
    })
}

/// Gives an unserialized object its properties.
fn fill(object: &Arc<dyn PhpObject>, properties: PhpArray) -> Outcome<()> {
    let (class, value) = (object.class(), Value::Object(Arc::clone(object)));
    if find_method(class, "__unserialize").is_some() {
        value.call("__unserialize", &[&properties.into()])?;
        return Ok(());
    }
    if let Some(entity) = object.downcast_ref::<EntityObject>() {
        for (key, property) in properties.iter() {
            entity.assign(&property_name(key), property.clone())?;
        }
    }
    if find_method(class, "__wakeup").is_some() {
        value.call("__wakeup", &[])?;
    }
    Ok(())
}

/// The name without the mark of a protected (`\0*\0`) or private
/// (`\0Class\0`) property.
fn property_name(key: &Key) -> String {
    let Key::Str(name) = key else {
        return key.to_value().text().unwrap_or_default();
    };
    let name = match name.strip_prefix(b"\0") {
        Some(marked) => marked.rsplit(|byte| *byte == 0).next().unwrap_or(marked),
        None => name,
    };
    String::from_utf8_lossy(name).into_owned()
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::{PhpArray, Value};
    use rstest::{fixture, rstest};

    use crate::{Class, Php, php};

    /// The classes of `oracle/record_serialized.php`.
    #[fixture]
    #[once]
    fn classes() {
        Class::new(r"Serialized\Parcel")
            .property("public $name = 'none'")
            .property("protected array $parts = []")
            .property("private ?Parcel $inner = null")
            .register();
        Class::new(r"Serialized\Waking")
            .property("private $state = 'asleep'")
            .method("__wakeup(): void", |this, _| {
                let state = format!("{}, awake", this.get("state")?.text()?);
                this.set("state", state)?;
                Ok(Value::Null)
            })
            .register();
        Class::new(r"Serialized\Own")
            .property("private $value = 1")
            .method("__serialize(): array", |this, _| {
                Ok(PhpArray::from_iter([("v", this.get("value")?)]).into())
            })
            .method("__unserialize(array $data): void", |this, arguments| {
                let value = arguments[0].item(&"v".into())?.int() + 1;
                this.set("value", value)?;
                Ok(Value::Null)
            })
            .register();
    }

    #[rstest]
    #[case::properties("properties", None)]
    #[case::same_object_twice("same_object_twice", None)]
    #[case::wakeup("wakeup", None)]
    #[case::own_methods("own_methods", None)]
    #[case::contains_itself("contains_itself", None)]
    #[case::one_class_allowed("one_class_allowed", Some(r"Serialized\Waking"))]
    fn objects_are_read_as_in_php(
        #[from(classes)] (): (),
        #[case] name: &str,
        #[case] allowed: Option<&str>,
    ) {
        let recorded: Value = include_str!("../tests/data/serialized.json").into();
        let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
        let recorded = recorded.item(&name.into()).unwrap();
        let data = |index: i64| {
            let text = recorded.item(&index.into()).unwrap();
            php::base64_decode(&[&text]).unwrap()
        };
        let options = allowed.map_or(Value::Null, |class| {
            let classes: Value = PhpArray::list([class.into()]).into();
            PhpArray::from_iter([("allowed_classes", classes)]).into()
        });

        let read = php::unserialize(&[&data(0), &options]).unwrap();

        let again = php::serialize(&[&read]).unwrap();
        assert_eq!(again.text().unwrap(), data(1).text().unwrap());
    }
}
