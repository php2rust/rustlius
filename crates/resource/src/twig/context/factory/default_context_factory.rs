//! `DefaultContextFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Twig/Context/Factory/DefaultContextFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Twig\Context\Factory\DefaultContextFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Twig\Context\Factory\ContextFactoryInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
        ])
        .method(
            "create(mixed $data, Operation $operation, Context $context): array",
            create,
        )
        .register();
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let operation = &args[1];
    let mut twig_context = Value::from(
        php_array!["operation" => operation.clone(), "resource_metadata" => operation.call("getResource", &[])?],
    );
    if operation.is_a(r"Sylius\Resource\Metadata\CollectionOperationInterface") {
        php::assign(&mut twig_context, &[Some("resources".into())], data.clone())?;
        let plural_name = match operation.call("getResource", &[])? {
            Value::Null => Value::Null,
            object => object.call("getPluralName", &[])?,
        };
        if !plural_name.is_null() {
            php::assign(
                &mut twig_context,
                &[Some(plural_name.clone())],
                data.clone(),
            )?;
        }
    } else {
        php::assign(&mut twig_context, &[Some("resource".into())], data.clone())?;
        let name = match operation.call("getResource", &[])? {
            Value::Null => Value::Null,
            object => object.call("getName", &[])?,
        };
        if !name.is_null() {
            php::assign(&mut twig_context, &[Some(name.clone())], data.clone())?;
        }
    }
    Ok(twig_context)
}
