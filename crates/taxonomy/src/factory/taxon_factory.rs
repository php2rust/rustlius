//! `TaxonFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy/Factory/TaxonFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxonomy\Factory\TaxonFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Taxonomy\Factory\TaxonFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Taxonomy\Model\TaxonInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $factory")
        .method("__construct(FactoryInterface $factory)", constructor)
        .method("createNew(): TaxonInterface", create_new)
        .method(
            "createForParent(TaxonInterface $parent): TaxonInterface",
            create_for_parent,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("factory")?.call("createNew", &[])
}

/// `createForParent()`.
fn create_for_parent(this: &Value, args: &[Value]) -> Outcome {
    let parent = &args[0];
    let taxon = this.call("createNew", &[])?;
    taxon.call("setParent", &[parent])?;
    Ok(taxon)
}
