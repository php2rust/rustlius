//! `OrdersCountProviderRegistry`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Statistics/Registry/OrdersCountProviderRegistry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Statistics\Registry\OrdersCountProviderRegistry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Statistics\Registry\OrdersCountProviderRegistryInterface",
            r"Sylius\Component\Core\Statistics\Registry\StatisticsProviderRegistryInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Statistics\Provider\OrdersCount\OrdersCountProviderInterface",
            "Traversable",
        ])
        .property("private array $ordersCountProviders")
        .method(
            "__construct(Traversable $ordersCountProviders)",
            constructor,
        )
        .method(
            "getByType(string $type): OrdersCountProviderInterface",
            get_by_type,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let orders_count_providers = &args[0];
    this.set(
        "ordersCountProviders",
        php::iterator_to_array(&[orders_count_providers])?,
    )?;
    Ok(Value::Null)
}

/// `getByType()`.
fn get_by_type(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    assert::key_exists(&[&this.get("ordersCountProviders")?, type_])?;
    this.get("ordersCountProviders")?.item(type_)
}
