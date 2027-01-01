//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/payment-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 4] = [
    ResourceNode::new(
        "gateway_config",
        &[
            ClassNode::new("model", "Sylius\\Component\\Payment\\Model\\GatewayConfig"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Payment\\Model\\GatewayConfigInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory"),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\PaymentBundle\\Form\\Type\\GatewayConfigType",
            ),
        ],
    ),
    ResourceNode::new(
        "payment_method",
        &[
            ClassNode::new("model", "Sylius\\Component\\Payment\\Model\\PaymentMethod"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Payment\\Model\\PaymentMethodInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\PaymentBundle\\Doctrine\\ORM\\PaymentMethodRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\TranslatableFactory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\PaymentBundle\\Form\\Type\\PaymentMethodType",
            ),
        ],
    )
    .translation(&[
        ClassNode::new(
            "model",
            "Sylius\\Component\\Payment\\Model\\PaymentMethodTranslation",
        ),
        ClassNode::new(
            "interface",
            "Sylius\\Component\\Payment\\Model\\PaymentMethodTranslationInterface",
        ),
        ClassNode::new(
            "controller",
            "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
        ),
        ClassNode::without_default("repository"),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory"),
        ClassNode::new(
            "form",
            "Sylius\\Bundle\\PaymentBundle\\Form\\Type\\PaymentMethodTranslationType",
        ),
    ]),
    ResourceNode::new(
        "payment",
        &[
            ClassNode::new("model", "Sylius\\Component\\Payment\\Model\\Payment"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Payment\\Model\\PaymentInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::without_default("repository"),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\PaymentBundle\\Form\\Type\\PaymentType",
            ),
        ],
    ),
    ResourceNode::new(
        "payment_request",
        &[
            ClassNode::new("model", "Sylius\\Component\\Payment\\Model\\PaymentRequest"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Payment\\Model\\PaymentRequestInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\PaymentBundle\\Doctrine\\ORM\\PaymentRequestRepository",
            ),
            ClassNode::new(
                "factory",
                "Sylius\\Component\\Payment\\Factory\\PaymentRequestFactory",
            )
            .or_empty(),
            ClassNode::without_default("form").null().or_empty(),
        ],
    ),
];
