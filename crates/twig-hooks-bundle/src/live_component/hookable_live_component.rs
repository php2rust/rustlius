//! `HookableLiveComponentTrait`.
//!
//! Upstream: sylius/twig-hooks/src/LiveComponent/HookableLiveComponentTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn hookable_live_component(class: Class) -> Class {
    class
        .property(r"?\Sylius\TwigHooks\Hookable\Metadata\HookableMetadata $hookableMetadata = null")
        .method(
            "hydrateHookableMetadata(\
                 $data): ?\\Sylius\\TwigHooks\\Hookable\\Metadata\\HookableMetadata",
            hydrate_hookable_metadata,
        )
        .method(
            "dehydrateHookableMetadata(\
                 ?\\Sylius\\TwigHooks\\Hookable\\Metadata\\HookableMetadata $metadata = null): \
                 ?array",
            dehydrate_hookable_metadata,
        )
        .attribute(
            "$hookableMetadata",
            "LiveProp",
            &[
                ("hydrateWith", "hydrateHookableMetadata".into()),
                ("dehydrateWith", "dehydrateHookableMetadata".into()),
            ],
        )
        .attribute(
            "$hookableMetadata",
            "ExposeInTemplate",
            &[("0", "hookable_metadata".into())],
        )
}

/// `hydrateHookableMetadata()`.
fn hydrate_hookable_metadata(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    if data.is_null() {
        return Ok(Value::Null);
    }
    construct(
        r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadata",
        &[
            &construct(
                r"Sylius\TwigHooks\Hook\Metadata\HookMetadata",
                &[
                    &data.item(&Value::from("renderedBy"))?,
                    &construct(r"Sylius\TwigHooks\Bag\DataBag", &[])?,
                ],
            )?,
            &construct(r"Sylius\TwigHooks\Bag\DataBag", &[])?,
            &construct(
                r"Sylius\TwigHooks\Bag\ScalarDataBag",
                &[&php::json_decode(&[
                    &data.item(&Value::from("configuration"))?,
                    &Value::from(true),
                ])?],
            )?,
            &match data.item(&Value::from("prefixes"))? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
        ],
    )
}

/// `dehydrateHookableMetadata()`.
fn dehydrate_hookable_metadata(_: &Value, args: &[Value]) -> Outcome {
    let metadata = &args[0];
    if metadata.is_null() {
        return Ok(Value::Null);
    }
    Ok(Value::from(
        php_array!["renderedBy" => metadata.get("renderedBy")?.get("name")?, "configuration" => php::json_encode(&[&metadata.get("configuration")?.call("all", &[])?])?, "prefixes" => metadata.get("prefixes")?],
    ))
}
