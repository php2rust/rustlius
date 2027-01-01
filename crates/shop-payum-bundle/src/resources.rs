//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/payum-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 1] = [ResourceNode::new(
    "payment_security_token",
    &[
        ClassNode::new(
            "model",
            "Sylius\\Bundle\\PayumBundle\\Model\\PaymentSecurityToken",
        ),
        ClassNode::new(
            "interface",
            "Sylius\\Bundle\\PayumBundle\\Model\\PaymentSecurityTokenInterface",
        ),
        ClassNode::new(
            "controller",
            "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
        ),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
    ],
)];
