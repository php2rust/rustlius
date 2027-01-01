//! The attributes that give a service its tag.
//!
//! Upstream: sylius/core-bundle DependencyInjection/SyliusCoreExtension.php

use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use php2rs_compatibility_tools::value::Value;
use symfony_dependency_injection::container_builder::ContainerBuilder;

/// `registerAutoconfiguration()`.
pub fn register(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsCatalogPromotionApplicatorCriteria",
        "sylius.catalog_promotion.applicator_criteria",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsCatalogPromotionPriceCalculator",
        "sylius.catalog_promotion.price_calculator",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("priority", 1, 0),
        ],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsEntityObserver",
        "sylius.entity_observer",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsOrderItemsTaxesApplicator",
        "sylius.taxation.items.applicator",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsOrderItemUnitsTaxesApplicator",
        "sylius.taxation.item_units.applicator",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsProductVariantMapProvider",
        "sylius.product_variant_data_map_provider",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsTaxCalculationStrategy",
        "sylius.taxation.calculation_strategy",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("priority", 2, 0),
        ],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsUriBasedSectionResolver",
        "sylius.uri_based_section_resolver",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\CoreBundle\\Attribute\\AsOrdersTotalsProvider",
        "sylius.statistics.orders_totals_provider",
        vec![TagValue::new("type", 0, Value::Null)],
    );
}
