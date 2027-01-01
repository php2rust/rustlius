//! `HookableComponentTrait`.
//!
//! Upstream: sylius/twig-hooks/src/Twig/Component/HookableComponentTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn hookable_component(class: Class) -> Class {
    class
        .property(r"?\Sylius\TwigHooks\Hookable\Metadata\HookableMetadata $hookableMetadata = null")
        .attribute(
            "$hookableMetadata",
            "ExposeInTemplate",
            &[("0", "hookable_metadata".into())],
        )
}
