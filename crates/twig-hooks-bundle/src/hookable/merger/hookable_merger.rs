//! `HookableMerger`.
//!
//! Upstream: sylius/twig-hooks/src/Hookable/Merger/HookableMerger.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hookable\Merger\HookableMerger";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hookable\Merger\HookableMergerInterface"])
        .import(&[r"Sylius\TwigHooks\Hookable\AbstractHookable"])
        .method(
            "merge(AbstractHookable ...$hookables): AbstractHookable",
            merge,
        )
        .method(
            "private createConstructorArguments(string $class, array $inputs): array",
            create_constructor_arguments,
        )
        .register();
}

/// `merge()`.
fn merge(this: &Value, args: &[Value]) -> Outcome {
    let hookables = php::rest(args, 0);
    if same(&Value::from(PhpArray::new()), &hookables) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "At least one hookable must be passed to merge.",
            )],
        )?);
    }
    let class = php::get_class(&[&php::end(&[&hookables])?])?;
    let serialized_hookables = php::array_map(&[
        &php::closure(move |args| {
            let hookable = &args[0];
            hookable.call("toArray", &[])
        }),
        &hookables,
    ])?;
    let inputs = php::array_merge(
        &php::values(&serialized_hookables)?
            .iter()
            .collect::<Vec<_>>(),
    )?;
    let arguments = this.call("createConstructorArguments", &[&class, &inputs])?;
    construct(
        &class.text()?,
        &php::values(&arguments)?.iter().collect::<Vec<_>>(),
    )
}

/// `createConstructorArguments()`.
fn create_constructor_arguments(_: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    let inputs = &args[1];
    let reflection = construct("ReflectionClass", &[class])?;
    let constructor = reflection.call("getConstructor", &[])?;
    let parameters = php::array_map(&[
        &php::closure(move |args| {
            let parameter = &args[0];
            parameter.call("getName", &[])
        }),
        &constructor.call("getParameters", &[])?,
    ])?;
    let mut arguments = Value::from(PhpArray::new());
    for (input_name, input) in inputs.pairs()? {
        if !php::in_array(&[&input_name, &parameters, &Value::from(true)])?.is_truthy() {
            continue;
        }
        php::assign(&mut arguments, &[Some(input_name.clone())], input.clone())?;
    }
    Ok(arguments)
}
