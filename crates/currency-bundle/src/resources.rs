//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/currency-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 2] = [
    ResourceNode::new(
        "currency",
        &[
            ClassNode::new("model", "Sylius\\Component\\Currency\\Model\\Currency"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Currency\\Model\\CurrencyInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\CurrencyBundle\\Doctrine\\ORM\\CurrencyRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory"),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\CurrencyBundle\\Form\\Type\\CurrencyType",
            ),
        ],
    ),
    ResourceNode::new(
        "exchange_rate",
        &[
            ClassNode::new("model", "Sylius\\Component\\Currency\\Model\\ExchangeRate"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Currency\\Model\\ExchangeRateInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\CurrencyBundle\\Doctrine\\ORM\\ExchangeRateRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory"),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\CurrencyBundle\\Form\\Type\\ExchangeRateType",
            ),
        ],
    ),
];
