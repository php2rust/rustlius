//! `RoutingExtension`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Integration/Symfony/RoutingExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Integration\Symfony\RoutingExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Factory\ExtensionInterface"])
        .import(&[
            r"Knp\Menu\ItemInterface",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .property("private UrlGeneratorInterface $generator")
        .method("__construct(UrlGeneratorInterface $generator)", constructor)
        .method("buildOptions(array $options = []): array", build_options)
        .method(
            "buildItem(ItemInterface $item, array $options): void",
            build_item,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("generator", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildOptions()`.
fn build_options(this: &Value, args: &[Value]) -> Outcome {
    let mut options = args[0].clone();
    if options.item(&Value::from("route"))?.is_truthy() {
        let params = match options.item(&Value::from("routeParameters"))? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        };
        let absolute = if options.has_item(&Value::from("routeAbsolute"))?
            && options.item(&Value::from("routeAbsolute"))?.is_truthy()
        {
            Value::from(0)
        } else {
            Value::from(1)
        };
        {
            let value = this.get("generator")?.call(
                "generate",
                &[&options.item(&Value::from("route"))?, &params, &absolute],
            )?;
            php::assign(&mut options, &[Some("uri".into())], value)?;
        }
        {
            let value = Value::from(
                php_array!["route" => options.item(&Value::from("route"))?, "parameters" => params.clone()],
            );
            php::assign(
                &mut options,
                &[Some("extras".into()), Some("routes".into()), None],
                value,
            )?;
        }
    }
    Ok(options)
}

/// `buildItem()`.
fn build_item(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
