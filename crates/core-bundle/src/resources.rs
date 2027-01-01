//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/core-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 8] = [
    ResourceNode::new(
        "product_image",
        &[
            ClassNode::new("model", "Sylius\\Component\\Core\\Model\\ProductImage"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Core\\Model\\ProductImageInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            )
            .or_empty(),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ],
    ),
    ResourceNode::new(
        "avatar_image",
        &[
            ClassNode::new("model", "Sylius\\Component\\Core\\Model\\AvatarImage"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Core\\Model\\AvatarImageInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            )
            .or_empty(),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ],
    ),
    ResourceNode::new(
        "taxon_image",
        &[
            ClassNode::new("model", "Sylius\\Component\\Core\\Model\\TaxonImage"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Core\\Model\\TaxonImageInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            )
            .or_empty(),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ],
    ),
    ResourceNode::new(
        "product_taxon",
        &[
            ClassNode::new("model", "Sylius\\Component\\Core\\Model\\ProductTaxon"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Core\\Model\\ProductTaxonInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\CoreBundle\\Controller\\ProductTaxonController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ],
    ),
    ResourceNode::new(
        "channel_pricing",
        &[
            ClassNode::new("model", "Sylius\\Component\\Core\\Model\\ChannelPricing"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Core\\Model\\ChannelPricingInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            )
            .or_empty(),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::without_default("repository"),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\CoreBundle\\Form\\Type\\Product\\ChannelPricingType",
            ),
        ],
    ),
    ResourceNode::new(
        "channel_pricing_log_entry",
        &[
            ClassNode::new(
                "model",
                "Sylius\\Component\\Core\\Model\\ChannelPricingLogEntry",
            ),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Core\\Model\\ChannelPricingLogEntryInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\CoreBundle\\Doctrine\\ORM\\ChannelPricingLogEntryRepository",
            ),
            ClassNode::new(
                "factory",
                "Sylius\\Component\\Core\\Factory\\ChannelPricingLogEntryFactory",
            )
            .or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\ResourceBundle\\Form\\Type\\DefaultResourceType",
            ),
        ],
    ),
    ResourceNode::new(
        "shop_billing_data",
        &[
            ClassNode::new("model", "Sylius\\Component\\Core\\Model\\ShopBillingData"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Core\\Model\\ShopBillingDataInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            )
            .or_empty(),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::without_default("repository"),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\CoreBundle\\Form\\Type\\ShopBillingDataType",
            ),
        ],
    ),
    ResourceNode::new(
        "channel_price_history_config",
        &[
            ClassNode::new(
                "model",
                "Sylius\\Component\\Core\\Model\\ChannelPriceHistoryConfig",
            ),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Core\\Model\\ChannelPriceHistoryConfigInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            )
            .or_empty(),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::without_default("repository"),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\ResourceBundle\\Form\\Type\\DefaultResourceType",
            ),
        ],
    ),
];
