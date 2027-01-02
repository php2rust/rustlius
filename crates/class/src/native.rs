//! The classes of PHP and of its libraries that the code of the shop makes.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError, RwLock};

use php2rs_compatibility_tools::value::datetime::{DateTime, DateTimeImmutable};
use php2rs_compatibility_tools::value::object::{ArrayIterator, ArrayObject};
use php2rs_compatibility_tools::value::spl::SplObjectStorage;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, ops};
use symfony_options_resolver::OptionsResolver;
use symfony_options_resolver::object::resolver_value;

use crate::weak_map::{self, WeakMap};
use crate::{Outcome, Php as _, construct as construct_value};

/// `new $class(...$arguments)` of one of these classes.
pub fn construct(class: &str, arguments: &[&Value]) -> Option<Value> {
    Some(match class {
        ArrayIterator::CLASS => {
            let array = arguments.first().and_then(|array| array.as_array());
            let flags = arguments.get(1).map_or(0, |flags| flags.int());
            let array = array.cloned().unwrap_or_default();
            Value::new_object(ArrayIterator::with_flags(array, flags))
        }
        // The declared class `ArrayObject` is the parent of other classes.
        ArrayObject::CLASS if arguments.iter().all(|array| array.as_array().is_some()) => {
            let array = arguments.first().and_then(|array| array.as_array());
            Value::new_object(ArrayObject::new(array.cloned().unwrap_or_default()))
        }
        r"Doctrine\Common\Collections\ArrayCollection" => {
            let array = arguments.first().and_then(|array| array.as_array());
            crate::collection::of(array.cloned().unwrap_or_default())
        }
        PriorityQueue::CLASS => Value::new_object(PriorityQueue::new(PriorityQueue::CLASS)),
        PriorityQueue::SPL_CLASS => Value::new_object(PriorityQueue::new(PriorityQueue::SPL_CLASS)),
        SplObjectStorage::CLASS => Value::new_object(SplObjectStorage::new()),
        weak_map::CLASS => Value::new_object(WeakMap::default()),
        OptionsResolver::CLASS => resolver_value(&OptionsResolver::new()),
        _ => return None,
    })
}

/// A static method of a class of PHP or of a library.
pub type StaticMethod = fn(&[&Value]) -> Outcome;

static STATIC_METHODS: RwLock<BTreeMap<(&str, &str), StaticMethod>> = RwLock::new(BTreeMap::new());

/// Gives `$class::$method()` of a class of a library.
pub fn register_static_method(class: &'static str, method: &'static str, body: StaticMethod) {
    STATIC_METHODS
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert((class, method), body);
}

/// The static method of a class of PHP or of a library.
pub(crate) fn static_method(class: &str, method: &str) -> Option<StaticMethod> {
    if (class, method) == ("DateTime", "createFromImmutable") {
        return Some(create_from_immutable);
    }
    STATIC_METHODS
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&(class, method))
        .copied()
}

/// `DateTime::createFromImmutable($date)`.
fn create_from_immutable(arguments: &[&Value]) -> Outcome {
    let date = arguments[0];
    let known = date
        .as_object()
        .and_then(|date| date.downcast_ref::<DateTimeImmutable>());
    if let Some(date) = known {
        Ok(DateTime::object(date.clone()))
    } else {
        let text = date.call("format", &[&Value::from("Y-m-d\\TH:i:s.uP")])?;
        construct_value("DateTime", &[&text])
    }
}

/// `Laminas\Stdlib\PriorityQueue` and `SplPriorityQueue`: the elements with the highest priority
/// are first, and those of one priority keep their order.
#[derive(Debug)]
struct PriorityQueue {
    class: &'static str,
    /// The elements in the order of the iteration.
    elements: Mutex<Vec<(i64, Value)>>,
}

impl PriorityQueue {
    const CLASS: &'static str = "Laminas\\Stdlib\\PriorityQueue";
    const SPL_CLASS: &'static str = "Laminas\\Stdlib\\SplPriorityQueue";

    const fn new(class: &'static str) -> Self {
        Self {
            class,
            elements: Mutex::new(Vec::new()),
        }
    }

    fn elements(&self) -> MutexGuard<'_, Vec<(i64, Value)>> {
        self.elements.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn insert(&self, value: Value, priority: i64) {
        let mut elements = self.elements();
        let index = elements.partition_point(|(other, _)| *other >= priority);
        elements.insert(index, (priority, value));
    }

    fn values(&self) -> PhpArray {
        PhpArray::list(self.elements().iter().map(|(_, value)| value.clone()))
    }
}

impl PhpObject for PriorityQueue {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(
            class,
            "Countable" | "IteratorAggregate" | "Traversable" | "Serializable"
        )
    }

    fn methods(&self) -> Vec<String> {
        ["insert", "toArray", "count", "isEmpty"]
            .map(str::to_owned)
            .to_vec()
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
        Some(Ok(match name.to_ascii_lowercase().as_str() {
            "insert" => {
                let priority = arguments.get(1).map_or(1, ops::to_int);
                self.insert(arguments.first().cloned().unwrap_or_default(), priority);
                Value::Null
            }
            "toarray" => self.values().into(),
            "count" => Value::Int(i64::try_from(self.elements().len()).unwrap_or(i64::MAX)),
            "isempty" => self.elements().is_empty().into(),
            _ => return None,
        }))
    }

    fn traverse(&self) -> Option<Result<Vec<(Value, Value)>, Thrown>> {
        let values = self.values();
        Some(Ok(values
            .iter()
            .map(|(key, value)| (key.to_value(), value.clone()))
            .collect()))
    }
}
