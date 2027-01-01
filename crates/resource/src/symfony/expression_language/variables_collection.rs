//! `VariablesCollection`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/ExpressionLanguage/VariablesCollection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\ExpressionLanguage\VariablesCollection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\ExpressionLanguage\VariablesCollectionInterface"])
        .property("private iterable $iterator")
        .method("__construct(iterable $iterator)", constructor)
        .method("getVariables(): array", get_variables)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("iterator", args[0].clone())?;
    assert::all_is_instance_of(&[
        &this.get("iterator")?,
        &Value::from(r"Sylius\Resource\Symfony\ExpressionLanguage\VariablesInterface"),
    ])?;
    Ok(Value::Null)
}

/// `getVariables()`.
fn get_variables(this: &Value, _: &[Value]) -> Outcome {
    let mut variables = Value::from(PhpArray::new());
    for (_, variable) in this.get("iterator")?.pairs()? {
        variables = php::array_merge(&[&variables, &variable.call("getVariables", &[])?])?;
    }
    Ok(variables)
}
