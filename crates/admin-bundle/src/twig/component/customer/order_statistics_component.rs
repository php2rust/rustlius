//! `OrderStatisticsComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Customer/OrderStatisticsComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Customer\OrderStatisticsComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ux_components::default_action::default_action)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Component\Core\Customer\Statistics\CustomerStatisticsProviderInterface",
            r"Sylius\Component\Core\Repository\CustomerRepositoryInterface",
        ])
        .property("?string $customerId = null")
        .property("protected readonly CustomerRepositoryInterface $customerRepository")
        .property("protected readonly CustomerStatisticsProviderInterface $statisticsProvider")
        .method(
            "__construct(\
                 CustomerRepositoryInterface $customerRepository, \
                 CustomerStatisticsProviderInterface $statisticsProvider)",
            constructor,
        )
        .method("getStatistics(): array", get_statistics)
        .attribute("", "AsLiveComponent", &[])
        .attribute("$customerId", "LiveProp", &[])
        .attribute(
            "getStatistics",
            "ExposeInTemplate",
            &[("name", "statistics".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerRepository", args[0].clone())?;
    this.set("statisticsProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `getStatistics()`.
fn get_statistics(this: &Value, _: &[Value]) -> Outcome {
    let customer = this
        .get("customerRepository")?
        .call("find", &[&this.get("customerId")?])?;
    if customer.is_null() {
        return Ok(Value::from(PhpArray::new()));
    }
    this.get("statisticsProvider")?
        .call("getCustomerStatistics", &[&customer])?
        .call("getPerChannelsStatistics", &[])
}
