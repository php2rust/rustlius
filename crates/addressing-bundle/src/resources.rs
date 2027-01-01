//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/addressing-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 6] = [
    ResourceNode::new(
        "address",
        &[
            ClassNode::new("model", "Sylius\\Component\\Addressing\\Model\\Address"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Addressing\\Model\\AddressInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\AddressingBundle\\Doctrine\\ORM\\AddressRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\AddressingBundle\\Form\\Type\\AddressType",
            ),
        ],
    ),
    ResourceNode::new(
        "address_log_entry",
        &[
            ClassNode::new(
                "model",
                "Sylius\\Component\\Addressing\\Model\\AddressLogEntry",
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
        "country",
        &[
            ClassNode::new("model", "Sylius\\Component\\Addressing\\Model\\Country"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Addressing\\Model\\CountryInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\AddressingBundle\\Doctrine\\ORM\\CountryRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\AddressingBundle\\Form\\Type\\CountryType",
            ),
        ],
    ),
    ResourceNode::new(
        "province",
        &[
            ClassNode::new("model", "Sylius\\Component\\Addressing\\Model\\Province"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Addressing\\Model\\ProvinceInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\AddressingBundle\\Doctrine\\ORM\\ProvinceRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\AddressingBundle\\Form\\Type\\ProvinceType",
            ),
        ],
    ),
    ResourceNode::new(
        "zone",
        &[
            ClassNode::new("model", "Sylius\\Component\\Addressing\\Model\\Zone"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Addressing\\Model\\ZoneInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\AddressingBundle\\Repository\\ZoneRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\AddressingBundle\\Form\\Type\\ZoneType",
            ),
        ],
    ),
    ResourceNode::new(
        "zone_member",
        &[
            ClassNode::new("model", "Sylius\\Component\\Addressing\\Model\\ZoneMember"),
            ClassNode::new(
                "interface",
                "Sylius\\Component\\Addressing\\Model\\ZoneMemberInterface",
            ),
            ClassNode::new(
                "controller",
                "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            ),
            ClassNode::new(
                "repository",
                "Sylius\\Bundle\\AddressingBundle\\Doctrine\\ORM\\ZoneMemberRepository",
            ),
            ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
            ClassNode::new(
                "form",
                "Sylius\\Bundle\\AddressingBundle\\Form\\Type\\ZoneMemberType",
            ),
        ],
    ),
];
