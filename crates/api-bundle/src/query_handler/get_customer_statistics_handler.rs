//! `GetCustomerStatisticsHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/QueryHandler/GetCustomerStatisticsHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\QueryHandler\GetCustomerStatisticsHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Query\GetCustomerStatistics",
            r"Sylius\Component\Core\Customer\Statistics\CustomerStatistics",
            r"Sylius\Component\Core\Customer\Statistics\CustomerStatisticsProviderInterface",
            r"Sylius\Component\Core\Repository\CustomerRepositoryInterface",
        ])
        .property("private CustomerRepositoryInterface $customerRepository")
        .property("private CustomerStatisticsProviderInterface $customerStatisticsProvider")
        .method(
            "__construct(\
                 CustomerRepositoryInterface $customerRepository, \
                 CustomerStatisticsProviderInterface $customerStatisticsProvider)",
            constructor,
        )
        .method(
            "__invoke(GetCustomerStatistics $query): CustomerStatistics",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerRepository", args[0].clone())?;
    this.set("customerStatisticsProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let query = &args[0];
    let customer = this
        .get("customerRepository")?
        .call("find", &[&query.call("getCustomerId", &[])?])?;
    if customer.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Core\Exception\CustomerNotFoundException",
            &[],
        )?);
    }
    this.get("customerStatisticsProvider")?
        .call("getCustomerStatistics", &[&customer])
}
