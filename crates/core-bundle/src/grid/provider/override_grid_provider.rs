//! `OverrideGridProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Grid/Provider/OverrideGridProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Grid\Provider\OverrideGridProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Provider\GridProviderInterface"])
        .import(&[
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Provider\GridProviderInterface",
        ])
        .property("private array $configuration")
        .property("private GridProviderInterface $chainGridProvider")
        .property("private GridProviderInterface $arrayGridProvider")
        .method(
            "__construct(\
                 array $configuration, GridProviderInterface $chainGridProvider, \
                 GridProviderInterface $arrayGridProvider)",
            constructor,
        )
        .method("get(string $code): Grid", get)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("configuration", args[0].clone())?;
    this.set("chainGridProvider", args[1].clone())?;
    this.set("arrayGridProvider", args[2].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let use_yaml_grid = match this
        .get("configuration")?
        .item(&Value::from("grids"))?
        .item(code)?
        .item(&Value::from("use_legacy_config"))?
    {
        Value::Null => match this
            .get("configuration")?
            .item(&Value::from("use_legacy_config"))?
        {
            Value::Null => Value::from(true),
            value => value,
        },
        value => value,
    };
    if use_yaml_grid.is_truthy() {
        match php::attempt(|| this.get("arrayGridProvider")?.call("get", &[code])) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Component\Grid\Exception\UndefinedGridException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    this.get("chainGridProvider")?.call("get", &[code])
}
