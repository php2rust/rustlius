//! `HooksRuntime`.
//!
//! Upstream: sylius/twig-hooks/src/Twig/Runtime/HooksRuntime.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Twig\Runtime\HooksRuntime";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Twig\Extension\RuntimeExtensionInterface"])
        .import(&[
            r"Sylius\TwigHooks\Bag\DataBagInterface",
            r"Sylius\TwigHooks\Bag\ScalarDataBagInterface",
            r"Sylius\TwigHooks\Hook\Normalizer\Name\NameNormalizerInterface",
            r"Sylius\TwigHooks\Hook\Normalizer\Prefix\PrefixNormalizerInterface",
            r"Sylius\TwigHooks\Hook\Renderer\HookRendererInterface",
            r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
        ])
        .property("private readonly HookRendererInterface $hookRenderer")
        .property("private readonly NameNormalizerInterface $nameNormalizer")
        .property("private readonly PrefixNormalizerInterface $prefixNormalizer")
        .property("private readonly bool $enableAutoprefixing")
        .method(
            "__construct(\
                 HookRendererInterface $hookRenderer, NameNormalizerInterface $nameNormalizer, \
                 PrefixNormalizerInterface $prefixNormalizer, bool $enableAutoprefixing)",
            constructor,
        )
        .method(
            "getHookableMetadata(array $context): HookableMetadata",
            get_hookable_metadata,
        )
        .method(
            "getHookableContext(array $context): DataBagInterface",
            get_hookable_context,
        )
        .method(
            "getHookableConfiguration(array $context): ScalarDataBagInterface",
            get_hookable_configuration,
        )
        .method("isHookable(array $context): bool", is_hookable)
        .method(
            "renderHook(\
                 string|array $hookNames, array $hookContext = [], array $twigVars = [], bool \
                 $only = false): string",
            render_hook,
        )
        .method(
            "private getPrefixes(array $hookContext, ?HookableMetadata $hookableMetadata): array",
            get_prefixes,
        )
        .method(
            "private getContext(\
                 array $hookContext, array $twigVars, ?HookableMetadata $hookableMetadata, bool \
                 $only = false): array",
            get_context,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("hookRenderer", args[0].clone())?;
    this.set("nameNormalizer", args[1].clone())?;
    this.set("prefixNormalizer", args[2].clone())?;
    this.set("enableAutoprefixing", args[3].clone())?;
    Ok(Value::Null)
}

/// `getHookableMetadata()`.
fn get_hookable_metadata(_: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let hookable_metadata = context.item(&Value::from("hookable_metadata"))?;
    if !hookable_metadata.is_a(r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata") {
        return Err(php::exception(
            r"Twig\Error\RuntimeError",
            &[&Value::from(
                "Trying to access hookable context inside a non-hookable.",
            )],
        )?);
    }
    Ok(hookable_metadata)
}

/// `getHookableContext()`.
fn get_hookable_context(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    this.call("getHookableMetadata", &[context])?.get("context")
}

/// `getHookableConfiguration()`.
fn get_hookable_configuration(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    this.call("getHookableMetadata", &[context])?
        .get("configuration")
}

/// `isHookable()`.
fn is_hookable(_: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    Ok(Value::from(
        php::array_key_exists(&[&Value::from("hookable_metadata"), context])?.is_truthy()
            && context
                .item(&Value::from("hookable_metadata"))?
                .is_a(r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata"),
    ))
}

/// `renderHook()`.
fn render_hook(this: &Value, args: &[Value]) -> Outcome {
    let mut hook_names = args[0].clone();
    let hook_context = &args[1];
    let mut twig_vars = args[2].clone();
    let only = &args[3];
    hook_names = if php::is_string(&[&hook_names])?.is_truthy() {
        Value::from(php_array![hook_names])
    } else {
        hook_names
    };
    hook_names = php::array_map(&[
        &Value::from(php_array![this.get("nameNormalizer")?, "normalize"]),
        &hook_names,
    ])?;
    let hookable_metadata = twig_vars.item(&Value::from("hookable_metadata"))?;
    assert::null_or_is_instance_of(&[
        &hookable_metadata,
        &Value::from(r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata"),
    ])?;
    php::unset(&mut twig_vars, &Value::from("hookable_metadata"))?;
    let context = this.call(
        "getContext",
        &[hook_context, &twig_vars, &hookable_metadata, only],
    )?;
    let prefixes = this.call("getPrefixes", &[hook_context, &hookable_metadata])?;
    if same(&Value::from(false), &this.get("enableAutoprefixing")?)
        || same(&Value::from(PhpArray::new()), &prefixes)
    {
        return this
            .get("hookRenderer")?
            .call("render", &[&hook_names, &context]);
    }
    let mut prefixed_hook_names = Value::from(PhpArray::new());
    for (_, hook_name) in hook_names.pairs()? {
        for (_, prefix) in prefixes.pairs()? {
            let format = if php::str_starts_with(&[&hook_name, &Value::from("#")])?.is_truthy() {
                "%s%s".into()
            } else {
                "%s.%s".into()
            };
            php::assign(
                &mut prefixed_hook_names,
                &[None],
                php::sprintf(&[&format, &prefix, &hook_name])?,
            )?;
        }
    }
    this.get("hookRenderer")?
        .call("render", &[&prefixed_hook_names, &context])
}

/// `getPrefixes()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn get_prefixes(this: &Value, args: &[Value]) -> Outcome {
    let hook_context = &args[0];
    let hookable_metadata = &args[1];
    let mut prefixes = Value::from(PhpArray::new());
    if !hookable_metadata.is_null() && hookable_metadata.call("hasPrefixes", &[])?.is_truthy() {
        prefixes = hookable_metadata.get("prefixes")?;
    }
    if php::array_key_exists(&[&Value::from("_prefixes"), hook_context])?.is_truthy() {
        prefixes = hook_context.item(&Value::from("_prefixes"))?;
    }
    php::array_map(&[
        &Value::from(php_array![this.get("prefixNormalizer")?, "normalize"]),
        &prefixes,
    ])
}

/// `getContext()`.
fn get_context(_: &Value, args: &[Value]) -> Outcome {
    let hook_context = &args[0];
    let twig_vars = &args[1];
    let hookable_metadata = &args[2];
    let only = &args[3];
    if only.is_truthy() {
        return Ok(hook_context.clone());
    }
    let context = match hookable_metadata {
        Value::Null => Value::from(PhpArray::new()),
        metadata => metadata.get("context")?.call("all", &[])?,
    };
    php::array_merge(&[twig_vars, &context, hook_context])
}
