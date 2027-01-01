//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/review-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 1] = [ResourceNode::new(
    "reviewer",
    &[
        ClassNode::without_default("model").required().or_empty(),
        ClassNode::new(
            "interface",
            "Sylius\\Component\\Review\\Model\\ReviewerInterface",
        ),
        ClassNode::without_default("repository"),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory"),
    ],
)];
