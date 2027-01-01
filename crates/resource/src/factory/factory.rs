//! `Factory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Factory/Factory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Factory\Factory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Factory\FactoryInterface"])
        .property("private $className")
        .setter("__construct(string $className)", "className")
        .method("createNew()", create_new)
        .register();
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    construct(&this.get("className")?.text()?, &[])
}
