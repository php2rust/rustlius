//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/locale-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 1] = [ResourceNode::new(
    "locale",
    &[
        ClassNode::new("model", "Sylius\\Component\\Locale\\Model\\Locale"),
        ClassNode::new(
            "interface",
            "Sylius\\Component\\Locale\\Model\\LocaleInterface",
        ),
        ClassNode::new(
            "controller",
            "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
        ),
        ClassNode::without_default("repository"),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ClassNode::new(
            "form",
            "Sylius\\Bundle\\LocaleBundle\\Form\\Type\\LocaleType",
        ),
    ],
)];
