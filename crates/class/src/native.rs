//! The classes of PHP and of its libraries that the code of the shop makes.

use std::sync::{Mutex, MutexGuard, PoisonError};

use php2rs_compatibility_tools::value::spl::SplObjectStorage;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, ops};
use symfony_options_resolver::OptionsResolver;
use symfony_options_resolver::object::resolver_value;

/// `new $class()` of one of these classes.
pub fn construct(class: &str) -> Option<Value> {
    Some(match class {
        PriorityQueue::CLASS => Value::new_object(PriorityQueue::default()),
        SplObjectStorage::CLASS => Value::new_object(SplObjectStorage::new()),
        OptionsResolver::CLASS => resolver_value(&OptionsResolver::new()),
        _ => return None,
    })
}

/// `Laminas\Stdlib\PriorityQueue`: the elements with the highest priority
/// are first, and those of one priority keep their order.
#[derive(Debug, Default)]
struct PriorityQueue {
    /// The elements in the order of the iteration.
    elements: Mutex<Vec<(i64, Value)>>,
}

impl PriorityQueue {
    const CLASS: &'static str = "Laminas\\Stdlib\\PriorityQueue";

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
        Self::CLASS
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
