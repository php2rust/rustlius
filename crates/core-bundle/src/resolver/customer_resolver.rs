//! `CustomerResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Resolver/CustomerResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Resolver\CustomerResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Resolver\CustomerResolverInterface"])
        .import(&[
            r"Sylius\Bundle\CoreBundle\Provider\CustomerProviderInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $customerFactory")
        .property("private CustomerProviderInterface $customerProvider")
        .method(
            "__construct(\
                 FactoryInterface $customerFactory, CustomerProviderInterface \
                 $customerProvider)",
            constructor,
        )
        .method("resolve(string $email): CustomerInterface", resolve)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerFactory", args[0].clone())?;
    this.set("customerProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    match php::attempt(|| this.get("customerProvider")?.call("provide", &[email])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Core\Exception\CustomerNotFoundException"],
            ) =>
        {
            let customer = this.get("customerFactory")?.call("createNew", &[])?;
            customer.call("setEmail", &[email])?;
            return Ok(customer);
        }
        Err(thrown) => return Err(thrown),
    }
}
