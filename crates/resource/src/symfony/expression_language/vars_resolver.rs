//! `VarsResolver`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/ExpressionLanguage/VarsResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\ExpressionLanguage\VarsResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\ExpressionLanguage\VarsResolverInterface"])
        .property("private readonly ArgumentParser $argumentParser")
        .method("__construct(ArgumentParser $argumentParser)", constructor)
        .method("resolve(array $vars): array", resolve)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("argumentParser", args[0].clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let mut vars = args[0].clone();
    for (key, mut value) in vars.pairs()? {
        if php::is_array(&[&value])?.is_truthy() {
            php::assign(
                &mut vars,
                &[Some(key.clone())],
                this.call("resolve", &[&value])?,
            )?;
            continue;
        }
        if !php::str_starts_with(&[&value, &Value::from("@=")])?.is_truthy() {
            continue;
        }
        value = php::str_replace(&[&Value::from("@="), &Value::from(""), &value])?;
        php::assign(
            &mut vars,
            &[Some(key.clone())],
            this.get("argumentParser")?
                .call("parseExpression", &[&value])?,
        )?;
    }
    Ok(vars)
}
