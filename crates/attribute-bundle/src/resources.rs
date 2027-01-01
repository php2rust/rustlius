//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/attribute-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 1] = [ResourceNode::new(
    "attribute",
    &[
        ClassNode::new("model", "Sylius\\Component\\Attribute\\Model\\Attribute"),
        ClassNode::new(
            "interface",
            "Sylius\\Component\\Attribute\\Model\\AttributeInterface",
        ),
        ClassNode::without_default("controller"),
        ClassNode::new(
            "repository",
            "Sylius\\Bundle\\AttributeBundle\\Doctrine\\ORM\\AttributeRepository",
        ),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\TranslatableFactory").or_empty(),
        ClassNode::without_default("form"),
    ],
)
.translation(&[
    ClassNode::new(
        "model",
        "Sylius\\Component\\Attribute\\Model\\AttributeTranslation",
    ),
    ClassNode::new(
        "interface",
        "Sylius\\Component\\Attribute\\Model\\AttributeTranslationInterface",
    ),
    ClassNode::new(
        "controller",
        "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
    ),
    ClassNode::new(
        "repository",
        "Sylius\\Bundle\\AttributeBundle\\Doctrine\\ORM\\AttributeTranslationRepository",
    ),
    ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
    ClassNode::without_default("form"),
])];
