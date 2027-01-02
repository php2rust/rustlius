//! `WeakMap`: values for objects, without keeping the objects.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value, object_id};

/// `WeakMap`.
#[derive(Debug, Default)]
pub struct WeakMap {
    entries: Mutex<Vec<(Weak<dyn PhpObject>, Value)>>,
}

impl WeakMap {
    /// `WeakMap::class`.
    pub const CLASS: &'static str = "WeakMap";

    /// The entries whose objects are still there.
    fn entries(&self) -> MutexGuard<'_, Vec<(Weak<dyn PhpObject>, Value)>> {
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|(object, _)| object.strong_count() > 0);
        entries
    }

    fn find(&self, object: &Object) -> Option<Value> {
        let entries = self.entries();
        let mut entries = entries.iter();
        let found = entries.find(|(known, _)| is_same(known, object));
        found.map(|(_, value)| value.clone())
    }
}

fn is_same(known: &Weak<dyn PhpObject>, object: &Object) -> bool {
    std::ptr::addr_eq(known.as_ptr(), Arc::as_ptr(object))
}

fn key(offset: &Value) -> Result<&Object, Thrown> {
    let wrong = || Thrown::new("TypeError", "WeakMap key must be an object", 0);
    offset.as_object().ok_or_else(wrong)
}

impl PhpObject for WeakMap {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        [
            "ArrayAccess",
            "Countable",
            "IteratorAggregate",
            "Traversable",
        ]
        .iter()
        .any(|known| class.eq_ignore_ascii_case(known))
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
            "offsetget" => self.offset_get(argument(0)),
            "offsetset" => {
                let done = self.offset_set(Some(argument(0)), argument(1).clone())?;
                Some(done.map(|()| Value::Null))
            }
            "offsetexists" => Some(self.offset_exists(argument(0))?.map(Value::Bool)),
            "offsetunset" => Some(self.offset_unset(argument(0))?.map(|()| Value::Null)),
            "count" => {
                let count = i64::try_from(self.entries().len());
                Some(Ok(count.unwrap_or(i64::MAX).into()))
            }
            _ => None,
        }
    }

    fn offset_get(&self, offset: &Value) -> Option<Result<Value, Thrown>> {
        Some(key(offset).and_then(|object| {
            self.find(object).ok_or_else(|| {
                let class = object.class();
                let id = object_id::spl_object_id(object);
                let message = format!("Object {class}#{id} not contained in WeakMap");
                Thrown::new("Error", message, 0)
            })
        }))
    }

    fn offset_exists(&self, offset: &Value) -> Option<Result<bool, Thrown>> {
        Some(key(offset).map(|object| self.find(object).is_some_and(|value| !value.is_null())))
    }

    fn offset_set(&self, offset: Option<&Value>, value: Value) -> Option<Result<(), Thrown>> {
        let Some(offset) = offset else {
            return Some(Err(Thrown::new("Error", "Cannot append to WeakMap", 0)));
        };
        Some(key(offset).map(|object| {
            let mut entries = self.entries();
            let known = entries.iter_mut().find(|(known, _)| is_same(known, object));
            // The old value goes after the lock: it can use the map.
            let old = match known {
                Some((_, old)) => std::mem::replace(old, value),
                None => {
                    entries.push((Arc::downgrade(object), value));
                    Value::Null
                }
            };
            drop(entries);
            drop(old);
        }))
    }

    fn offset_unset(&self, offset: &Value) -> Option<Result<(), Thrown>> {
        Some(key(offset).map(|object| {
            let mut entries = self.entries();
            entries.retain(|(known, _)| !is_same(known, object));
        }))
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        let entries = self.entries();
        let pairs = entries.iter().filter_map(|(object, value)| {
            let object = object.upgrade()?;
            Some((Value::Object(object), value.clone()))
        });
        Some(Ok(pairs.collect()))
    }
}
