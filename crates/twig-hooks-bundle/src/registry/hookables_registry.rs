//! `HookablesRegistry`.
//!
//! Upstream: sylius/twig-hooks/src/Registry/HookablesRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Registry\HookablesRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Sylius\TwigHooks\Hookable\Merger\HookableMergerInterface"])
        .property("private array $hookables = []")
        .property("private readonly HookableMergerInterface $hookableMerger")
        .method(
            "__construct(iterable $hookables, HookableMergerInterface $hookableMerger)",
            constructor,
        )
        .method("getHookNames(): array", get_hook_names)
        .method(
            "getEnabledFor(string|array $hooksNames): array",
            get_enabled_for,
        )
        .method("getFor(string|array $hooksNames): array", get_for)
        .method(
            "private mergeHookables(array $hooksNames): array",
            merge_hookables,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("hookableMerger", args[1].clone())?;
    let hookables = &args[0];
    for (_, hookable) in hookables.pairs()? {
        if !hookable.is_a(r"Sylius\TwigHooks\Hookable\AbstractHookable") {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("All elements must be an instance of \"%s\"."),
                    &Value::from(r"Sylius\TwigHooks\Hookable\AbstractHookable"),
                ])?],
            )?);
        }
        this.assign_item(
            "hookables",
            &[Some(hookable.get("hookName")?), Some(hookable.get("name")?)],
            hookable.clone(),
        )?;
    }
    Ok(Value::Null)
}

/// `getHookNames()`.
fn get_hook_names(this: &Value, _: &[Value]) -> Outcome {
    php::array_keys(&[&this.get("hookables")?])
}

/// `getEnabledFor()`.
fn get_enabled_for(this: &Value, args: &[Value]) -> Outcome {
    let mut hooks_names = args[0].clone();
    hooks_names = if php::is_string(&[&hooks_names])?.is_truthy() {
        Value::from(php_array![hooks_names])
    } else {
        hooks_names
    };
    let hookables = php::array_values(&[&php::array_filter(&[
        &this.call("mergeHookables", &[&hooks_names])?,
        &php::closure(|args| {
            let hookable = &args[0];
            Ok(Value::from(
                !hookable.is_a(r"Sylius\TwigHooks\Hookable\DisabledHookable"),
            ))
        }),
    ])?])?;
    let priority_queue = construct(r"Laminas\Stdlib\SplPriorityQueue", &[])?;
    for (_, hookable) in hookables.pairs()? {
        priority_queue.call("insert", &[&hookable, &hookable.call("priority", &[])?])?;
    }
    priority_queue.call("toArray", &[])
}

/// `getFor()`.
fn get_for(this: &Value, args: &[Value]) -> Outcome {
    let mut hooks_names = args[0].clone();
    hooks_names = if php::is_string(&[&hooks_names])?.is_truthy() {
        Value::from(php_array![hooks_names])
    } else {
        hooks_names
    };
    let hookables = this.call("mergeHookables", &[&hooks_names])?;
    let priority_queue = construct(r"Laminas\Stdlib\SplPriorityQueue", &[])?;
    for (_, hookable) in hookables.pairs()? {
        priority_queue.call("insert", &[&hookable, &hookable.call("priority", &[])?])?;
    }
    priority_queue.call("toArray", &[])
}

/// `mergeHookables()`.
fn merge_hookables(this: &Value, args: &[Value]) -> Outcome {
    let hooks_names = &args[0];
    let mut merged_hookables = Value::from(PhpArray::new());
    for (_, hook_name) in php::array_reverse(&[hooks_names])?.pairs()? {
        let hookables = match this.get("hookables")?.item(&hook_name)? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        };
        for (hookable_name, mut hookable) in hookables.pairs()? {
            if php::array_key_exists(&[&hookable_name, &merged_hookables])?.is_truthy() {
                hookable = this.get("hookableMerger")?.call(
                    "merge",
                    &[&merged_hookables.item(&hookable_name)?, &hookable],
                )?;
            }
            php::assign(
                &mut merged_hookables,
                &[Some(hookable_name.clone())],
                hookable,
            )?;
        }
    }
    php::array_values(&[&merged_hookables])
}
