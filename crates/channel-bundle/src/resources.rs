//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/channel-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 1] = [ResourceNode::new(
    "channel",
    &[
        ClassNode::new("model", "Sylius\\Component\\Channel\\Model\\Channel"),
        ClassNode::new(
            "interface",
            "Sylius\\Component\\Channel\\Model\\ChannelInterface",
        ),
        ClassNode::new(
            "controller",
            "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
        ),
        ClassNode::without_default("repository"),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
        ClassNode::new(
            "form",
            "Sylius\\Bundle\\ChannelBundle\\Form\\Type\\ChannelType",
        ),
    ],
)];
