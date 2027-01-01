//! `OrderSequence`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Order/Model/OrderSequence.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Order\Model\OrderSequence";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Order\Model\OrderSequenceInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $index = 0")
        .getter("getId()", "id")
        .getter("getIndex(): int", "index")
        .method("incrementIndex(): void", increment_index)
        .register();
}

/// `incrementIndex()`.
fn increment_index(this: &Value, _: &[Value]) -> Outcome {
    this.set("index", ops::add(&this.get("index")?, &Value::from(1))?)?;
    Ok(Value::Null)
}
