//! `CustomerProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Provider/CustomerProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Provider\CustomerProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Provider\CustomerProviderInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Repository\CustomerRepositoryInterface",
            r"Sylius\Component\User\Canonicalizer\CanonicalizerInterface",
        ])
        .property("private CustomerRepositoryInterface $customerRepository")
        .property("private CanonicalizerInterface $canonicalizer")
        .method(
            "__construct(\
                 CustomerRepositoryInterface $customerRepository, CanonicalizerInterface \
                 $canonicalizer)",
            constructor,
        )
        .method("provide(string $email): CustomerInterface", provide)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerRepository", args[0].clone())?;
    this.set("canonicalizer", args[1].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    let email_canonical = this.get("canonicalizer")?.call("canonicalize", &[email])?;
    let customer = this.get("customerRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["emailCanonical" => email_canonical.clone()],
        )],
    )?;
    if customer.is_null() {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Core\Exception\CustomerNotFoundException",
            "withEmail",
            &[email],
        )?));
    }
    Ok(customer)
}
