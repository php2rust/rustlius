//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/customer-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 2] = [
    ResourceNode::new(
        "customer",
        &[
            ClassNode::new("model", "Sylius\\Component\\Customer\\Model\\Customer"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Customer\\Model\\CustomerInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\CustomerBundle\\Form\\Type\\CustomerType",
            ),
        ],
    ),
    ResourceNode::new(
        "customer_group",
        &[
            ClassNode::new("model", "Sylius\\Component\\Customer\\Model\\CustomerGroup"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Customer\\Model\\CustomerGroupInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\CustomerBundle\\Doctrine\\ORM\\CustomerGroupRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\CustomerBundle\\Form\\Type\\CustomerGroupType",
            ),
        ],
    ),
];
