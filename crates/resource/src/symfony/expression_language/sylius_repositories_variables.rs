//! `SyliusRepositoriesVariables`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/ExpressionLanguage/SyliusRepositoriesVariables.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\ExpressionLanguage\SyliusRepositoriesVariables";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\ExpressionLanguage\VariablesInterface"])
        .import(&[r"Psr\Container\ContainerInterface"])
        .property("private readonly ContainerInterface $repositories")
        .method("__construct(ContainerInterface $repositories)", constructor)
        .method("getVariables(): array", get_variables)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("repositories", args[0].clone())?;
    Ok(Value::Null)
}

/// `getVariables()`.
fn get_variables(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["sylius_repositories" => this.get("repositories")?],
    ))
}
