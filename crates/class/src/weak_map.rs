//! `WeakMap`.
//!
//! Upstream: none

use std::sync::{Arc, Mutex, PoisonError, Weak};

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value, object_id};

use crate::Outcome;

pub(crate) const CLASS: &str = "WeakMap";

type Entry = (Weak<dyn PhpObject>, Value);

/// Values for objects, which go away with their objects.
#[derive(Debug, Default)]
pub(crate) struct WeakMap {
    entries: Mutex<Vec<Entry>>,
}

fn key(offset: &Value) -> Outcome<&Object> {
    offset
        .as_object()
        .ok_or_else(|| Thrown::new("TypeError", "WeakMap key must be an object", 0))
}

impl WeakMap {
    /// Calls `with` with the entries whose objects are still there.
    fn with<T>(&self, with: impl FnOnce(&mut Vec<Entry>) -> T) -> T {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|(object, _)| object.strong_count() > 0);
        with(&mut entries)
    }

    fn find(&self, object: &Object) -> Option<Value> {
        self.with(|entries| {
            let mut entries = entries.iter();
            let found = entries.find(|(known, _)| is_same(known, object));
            found.map(|(_, value)| value.clone())
        })
    }
}

fn is_same(known: &Weak<dyn PhpObject>, object: &Object) -> bool {
    std::ptr::addr_eq(known.as_ptr(), Arc::as_ptr(object))
}

impl PhpObject for WeakMap {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(
            class,
            "ArrayAccess" | "Countable" | "IteratorAggregate" | "Traversable"
        )
    }

    fn methods(&self) -> Vec<String> {
        [
            "offsetGet",
            "offsetSet",
            "offsetExists",
            "offsetUnset",
            "count",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        let argument = |index: usize| arguments.get(index).unwrap_or(&Value::Null);
        match name.to_ascii_lowercase().as_str() {
            "offsetget" => Some(key(argument(0)).and_then(|object| {
                self.find(object).ok_or_else(|| {
                    let class = object.class();
                    let id = object_id::spl_object_id(object);
                    let message = format!("Object {class}#{id} not contained in WeakMap");
                    Thrown::new("Error", message, 0)
                })
            })),
            "offsetset" => {
                let done = self.offset_set(Some(argument(0)), argument(1).clone())?;
                Some(done.map(|()| Value::Null))
            }
            "offsetexists" => Some(self.offset_exists(argument(0))?.map(Value::Bool)),
            "offsetunset" => Some(self.offset_unset(argument(0))?.map(|()| Value::Null)),
            "count" => Some(self.php_count()?.map(Value::Int)),
            _ => None,
        }
    }

    /// As with `??`, an object that is not in the map gives null.
    fn offset_get(&self, offset: &Value) -> Option<Outcome> {
        Some(key(offset).map(|object| self.find(object).unwrap_or(Value::Null)))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Outcome<bool>> {
        Some(key(offset).map(|object| self.find(object).is_some_and(|value| !value.is_null())))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Outcome<()>> {
        let Some(offset) = offset else {
            let message = "Cannot append to WeakMap";
            return Some(Err(Thrown::new("Error", message, 0)));
        };
        Some(key(offset).map(|object| {
            // The old value goes away when the map is free again.
            let _old = self.with(|entries| {
                let known = entries.iter_mut().find(|(known, _)| is_same(known, object));
                if let Some((_, known)) = known {
                    return Some(std::mem::replace(known, value));
                }
                entries.push((Arc::downgrade(object), value));
                None
            });
        }))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Outcome<()>> {
        Some(key(offset).map(|object| {
            let _old = self.with(|entries| {
                let index = entries
                    .iter()
                    .position(|(known, _)| is_same(known, object))?;
                Some(entries.remove(index))
            });
        }))
    }

    fn php_count(&self) -> Option<Outcome<i64>> {
        let count = self.with(|entries| entries.len());
        Some(Ok(i64::try_from(count).unwrap_or(i64::MAX)))
    }

    fn traverse(&self) -> Option<Outcome<Vec<(Value, Value)>>> {
        let pairs = self.with(|entries| {
            let pairs = entries.iter();
            let pairs = pairs.filter_map(|(object, value)| {
                Some((Value::Object(object.upgrade()?), value.clone()))
            });
            pairs.collect()
        });
        Some(Ok(pairs))
    }
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::Value;
    use rstest::rstest;

    use crate::{Php, construct, php};

    #[rstest]
    fn a_value_goes_away_with_its_object() {
        let mut map = construct("WeakMap", &[]).unwrap();
        let object = || construct("SplObjectStorage", &[]).unwrap();
        let (kept, dropped) = (object(), object());
        let list = [Some(kept.clone()), Some("list".into()), None];
        php::assign(&mut map, &list, 1.into()).unwrap();
        php::assign(&mut map, &list, 2.into()).unwrap();
        php::assign(&mut map, &[Some(dropped.clone())], 3.into()).unwrap();
        assert!(php::count(&[&map]).unwrap().identical(&2.into()));

        drop(dropped);

        assert!(php::count(&[&map]).unwrap().identical(&1.into()));
        let numbers = map.item(&kept).unwrap().item(&"list".into()).unwrap();
        assert_eq!(php::json_encode(&[&numbers]).unwrap(), "[1,2]".into());
        assert!(map.item(&object()).unwrap().is_null());

        php::unset(&mut map, &kept).unwrap();

        assert!(!map.has_item(&kept).unwrap());
        assert!(map.item(&Value::Null).is_err());
    }
}
