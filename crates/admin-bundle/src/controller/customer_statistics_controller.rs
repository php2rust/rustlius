//! `CustomerStatisticsController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Controller/CustomerStatisticsController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Controller\CustomerStatisticsController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Customer\Statistics\CustomerStatisticsProviderInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Twig\Environment",
        ])
        .property("private CustomerStatisticsProviderInterface $statisticsProvider")
        .property("private RepositoryInterface $customerRepository")
        .property("private Environment $templatingEngine")
        .method(
            "__construct(\
                 CustomerStatisticsProviderInterface $statisticsProvider, RepositoryInterface \
                 $customerRepository, Environment $templatingEngine)",
            constructor,
        )
        .method("renderAction(Request $request): Response", render_action)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("statisticsProvider", args[0].clone())?;
    this.set("customerRepository", args[1].clone())?;
    this.set("templatingEngine", args[2].clone())?;
    Ok(Value::Null)
}

/// `renderAction()`.
fn render_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let customer_id = request
        .get("query")?
        .call("get", &[&Value::from("customerId")])?;
    let customer = this
        .get("customerRepository")?
        .call("find", &[&customer_id])?;
    if customer.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[
                &Value::from(400),
                &php::sprintf(&[
                    &Value::from("Customer with id %s doesn't exist."),
                    &php::strval(&customer_id)?,
                ])?,
            ],
        )?);
    }
    let customer_statistics = this
        .get("statisticsProvider")?
        .call("getCustomerStatistics", &[&customer])?;
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&this.get("templatingEngine")?.call(
            "render",
            &[
                &Value::from("@SyliusAdmin/Customer/Show/Statistics/index.html.twig"),
                &Value::from(php_array!["statistics" => customer_statistics.clone()]),
            ],
        )?],
    )
}
