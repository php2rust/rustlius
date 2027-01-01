//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/inventory-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 1] = [ResourceNode::new(
    "inventory_unit",
    &[
        ClassNode::new(
            "model",
            "Sylius\\Component\\Inventory\\Model\\InventoryUnit",
        ),
        ClassNode::new(
            "interface",
            "Sylius\\Component\\Inventory\\Model\\InventoryUnitInterface",
        ),
        ClassNode::new(
            "controller",
            "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
        ),
        ClassNode::without_default("repository"),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
    ],
)];
