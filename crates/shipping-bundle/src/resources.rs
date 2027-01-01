//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/shipping-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 5] = [
    ResourceNode::new(
        "shipment",
        &[
            ClassNode::new("model", "Sylius\\Component\\Shipping\\Model\\Shipment"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Shipping\\Model\\ShipmentInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\ShippingBundle\\Form\\Type\\ShipmentType",
            ),
        ],
    ),
    ResourceNode::new(
        "shipment_unit",
        &[
            ClassNode::new("model", "Sylius\\Component\\Shipping\\Model\\ShipmentUnit"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Shipping\\Model\\ShipmentUnitInterface",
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
        "shipping_method",
        &[
            ClassNode::new(
                "model",
                "Sylius\\Component\\Shipping\\Model\\ShippingMethod",
            ),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Shipping\\Model\\ShippingMethodInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\TranslatableFactory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\ShippingBundle\\Form\\Type\\ShippingMethodType",
            ),
        ],
    )
    .translation(&[
        ClassNode::new(
            "model",
            "Sylius\\Component\\Shipping\\Model\\ShippingMethodTranslation",
        ),
        ClassNode::new(
            "interface",
            "Sylius\\Component\\Shipping\\Model\\ShippingMethodTranslationInterface",
        ),
        ClassNode::new(
            "controller",
            "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
        ),
        ClassNode::without_default("repository"),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ClassNode::new(
            "form",
            "Sylius\\Bundle\\ShippingBundle\\Form\\Type\\ShippingMethodTranslationType",
        ),
    ]),
    ResourceNode::new(
        "shipping_method_rule",
        &[
            ClassNode::new(
                "model",
                "Sylius\\Component\\Shipping\\Model\\ShippingMethodRule",
            ),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Shipping\\Model\\ShippingMethodRuleInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\ShippingBundle\\Form\\Type\\ShippingMethodRuleType",
            ),
        ],
    ),
    ResourceNode::new(
        "shipping_category",
        &[
            ClassNode::new(
                "model",
                "Sylius\\Component\\Shipping\\Model\\ShippingCategory",
            ),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Shipping\\Model\\ShippingCategoryInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\ShippingBundle\\Form\\Type\\ShippingCategoryType",
            ),
        ],
    ),
];
