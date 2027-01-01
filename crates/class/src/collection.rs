//! The Doctrine collections in the properties of the models.

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_doctrine_orm::collection_object::ArrayCollectionObject;

use crate::{Outcome, Php};

/// `new ArrayCollection($elements)`.
pub fn of(elements: PhpArray) -> Value {
    ArrayCollectionObject::value(elements)
}

/// `new ArrayCollection()`.
pub fn empty() -> Value {
    of(PhpArray::new())
}

/// `$collection->isEmpty()`.
pub fn is_empty(collection: &Value) -> Outcome<bool> {
    collection
        .call("isEmpty", &[])
        .map(|value| value.is_truthy())
}

/// `new ArrayCollection($elements)` from a value.
pub fn from(elements: &Value) -> Outcome {
    let mut array = PhpArray::new();
    for (key, value) in elements.pairs()? {
        array.insert(crate::php::key(&key)?, value);
    }
    Ok(of(array))
}
