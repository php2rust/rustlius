//! `DoctrineProxyObjectResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/PaymentRequest/Resolver/DoctrineProxyObjectResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\PaymentRequest\Resolver\DoctrineProxyObjectResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\PayumBundle\PaymentRequest\Resolver\DoctrineProxyObjectResolverInterface"])
.import(&[r"Doctrine\ORM\EntityManagerInterface", r"Sylius\Component\Payment\Model\PaymentRequestInterface"])
.property("private EntityManagerInterface $entityManager")
.method("__construct(EntityManagerInterface $entityManager)", constructor)
.method("resolve(PaymentRequestInterface $paymentRequest): void", resolve)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("entityManager", args[0].clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let mut payment = payment_request.call("getPayment", &[])?;
    if payment.is_a(r"Doctrine\Persistence\Proxy") {
        this.get("entityManager")?.call("detach", &[&payment])?;
        payment = this.get("entityManager")?.call(
            "find",
            &[
                &Value::from(r"Sylius\Component\Core\Model\PaymentInterface"),
                &payment.call("getId", &[])?,
            ],
        )?;
        payment_request.call("setPayment", &[&payment])?;
    }
    Ok(Value::Null)
}
