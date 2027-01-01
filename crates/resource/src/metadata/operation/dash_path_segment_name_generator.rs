//! `DashPathSegmentNameGenerator`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Operation/DashPathSegmentNameGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Operation\DashPathSegmentNameGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Metadata\Operation\PathSegmentNameGeneratorInterface"])
        .import(&[r"Sylius\Resource\Metadata\Inflector\InflectorInterface"])
        .property("private readonly InflectorInterface $inflector")
        .method("__construct(InflectorInterface $inflector)", constructor)
        .method(
            "getSegmentName(string $name, bool $pluralize = true): string",
            get_segment_name,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("inflector", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSegmentName()`.
fn get_segment_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let pluralize = &args[1];
    Ok(if pluralize.is_truthy() {
        this.get("inflector")?.call(
            "dashize",
            &[&this.get("inflector")?.call("pluralize", &[name])?],
        )?
    } else {
        this.get("inflector")?.call("dashize", &[name])?
    })
}
