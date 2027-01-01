//! The resources of the bundle and their default classes.
//!
//! Upstream: sylius/taxonomy-bundle DependencyInjection/Configuration.php

use resource_bundle::resource_node::{ClassNode, ResourceNode};

pub const RESOURCES: [ResourceNode; 1] = [ResourceNode::new(
    "taxon",
    &[
        ClassNode::new("model", "Sylius\\Component\\Taxonomy\\Model\\Taxon"),
        ClassNode::new(
            "interface",
            "Sylius\\Component\\Taxonomy\\Model\\TaxonInterface",
        ),
        ClassNode::new(
            "controller",
            "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
        ),
        ClassNode::without_default("repository"),
        ClassNode::new("factory", "Sylius\\Resource\\Factory\\TranslatableFactory").or_empty(),
        ClassNode::new(
            "form",
            "Sylius\\Bundle\\TaxonomyBundle\\Form\\Type\\TaxonType",
        ),
    ],
)
.translation(&[
    ClassNode::new(
        "model",
        "Sylius\\Component\\Taxonomy\\Model\\TaxonTranslation",
    ),
    ClassNode::new(
        "interface",
        "Sylius\\Component\\Taxonomy\\Model\\TaxonTranslationInterface",
    ),
    ClassNode::new(
        "controller",
        "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
    ),
    ClassNode::without_default("repository"),
    ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
    ClassNode::new(
        "form",
        "Sylius\\Bundle\\TaxonomyBundle\\Form\\Type\\TaxonTranslationType",
    ),
])];
