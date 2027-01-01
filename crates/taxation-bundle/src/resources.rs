//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/taxation-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 2] = [
    ResourceNode::new(
        "tax_category",
        &[
            ClassNode::new("model", "Sylius\\Component\\Taxation\\Model\\TaxCategory"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Taxation\\Model\\TaxCategoryInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\TaxationBundle\\Form\\Type\\TaxCategoryType",
            ),
        ],
    ),
    ResourceNode::new(
        "tax_rate",
        &[
            ClassNode::new("model", "Sylius\\Component\\Taxation\\Model\\TaxRate"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Taxation\\Model\\TaxRateInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\TaxationBundle\\Form\\Type\\TaxRateType",
            ),
        ],
    ),
];
