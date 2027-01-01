//! `InvokableGrid`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Grid/InvokableGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Grid\InvokableGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\GridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private $code")
        .property("private readonly string $name")
        .property("private readonly ?string $class")
        .property("private readonly ?string $resourceClass")
        .property("readonly ?string $buildMethod")
        .property("private readonly ?string $provider")
        .method(
            "__construct(\
                 object|callable $code, string $name, ?string $class = null, ?string \
                 $resourceClass = null, ?string $buildMethod = null, ?string $provider = null)",
            constructor,
        )
        .method("__invoke(GridBuilderInterface $builder): void", invoke)
        .getter("getName(): string", "name")
        .getter("getClass(): ?string", "class")
        .getter("getResourceClass(): ?string", "resourceClass")
        .getter("getProvider(): ?string", "provider")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("name", args[1].clone())?;
    this.set("class", args[2].clone())?;
    this.set("resourceClass", args[3].clone())?;
    this.set("buildMethod", args[4].clone())?;
    this.set("provider", args[5].clone())?;
    let mut code = args[0].clone();
    if !php::is_callable(&[&code])?.is_truthy() {
        code = Value::from(php_array![code.clone(), this.get("buildMethod")?]);
    }
    if !php::is_callable(&[&code])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Grid\Exception\LogicException",
            &[&Value::from("Your grid should be a callable.")],
        )?);
    }
    this.set("code", code.clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    this.get("code")?.run(&[builder])?;
    Ok(Value::Null)
}
