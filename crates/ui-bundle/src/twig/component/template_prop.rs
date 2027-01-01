//! `TemplatePropTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/Component/TemplatePropTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn template_prop(class: Class) -> Class {
    class
        .property("?string $template = null")
        .attribute("$template", "LiveProp", &[])
}
