//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/order-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 5] = [
    ResourceNode::new(
        "order",
        &[
            ClassNode::new("model", "Sylius\\Component\\Order\\Model\\Order"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Order\\Model\\OrderInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new("form", "Sylius\\Bundle\\OrderBundle\\Form\\Type\\OrderType"),
        ],
    ),
    ResourceNode::new(
        "order_item",
        &[
            ClassNode::new("model", "Sylius\\Component\\Order\\Model\\OrderItem"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Order\\Model\\OrderItemInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\OrderBundle\\Form\\Type\\OrderItemType",
            ),
        ],
    ),
    ResourceNode::new(
        "order_item_unit",
        &[
            ClassNode::new("model", "Sylius\\Component\\Order\\Model\\OrderItemUnit"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Order\\Model\\OrderItemUnitInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new(
                "factory",
                "Sylius\\Component\\Order\\Factory\\OrderItemUnitFactory",
            )
            .or_empty(),
        ],
    ),
    ResourceNode::new(
        "adjustment",
        &[
            ClassNode::new("model", "Sylius\\Component\\Order\\Model\\Adjustment"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Order\\Model\\AdjustmentInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ],
    ),
    ResourceNode::new(
        "order_sequence",
        &[
            ClassNode::new("model", "Sylius\\Component\\Order\\Model\\OrderSequence"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Order\\Model\\OrderSequenceInterface",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ],
    ),
];
