//! `OrdersTotalsProvidersRegistry`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Registry/OrdersTotalsProvidersRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Statistics\Registry\OrdersTotalsProvidersRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Statistics\Registry\OrdersTotalsProviderRegistryInterface",
            r"Sylius\Component\Core\Statistics\Registry\StatisticsProviderRegistryInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Statistics\Provider\OrdersTotals\OrdersTotalsProviderInterface",
            "Traversable",
        ])
        .property("private array $ordersTotalProviders")
        .method(
            "__construct(Traversable $ordersTotalsProviders)",
            constructor,
        )
        .method(
            "getByType(string $type): OrdersTotalsProviderInterface",
            get_by_type,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let orders_totals_providers = &args[0];
    this.set(
        "ordersTotalProviders",
        php::iterator_to_array(&[orders_totals_providers])?,
    )?;
    Ok(Value::Null)
}

/// `getByType()`.
fn get_by_type(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    assert::key_exists(&[&this.get("ordersTotalProviders")?, type_])?;
    this.get("ordersTotalProviders")?.item(type_)
}
