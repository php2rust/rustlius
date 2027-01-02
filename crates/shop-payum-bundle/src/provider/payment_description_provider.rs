//! `PaymentDescriptionProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Provider/PaymentDescriptionProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Provider\PaymentDescriptionProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\PayumBundle\Provider\PaymentDescriptionProviderInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\PaymentInterface",
            r"Symfony\Contracts\Translation\TranslatorInterface",
        ])
        .property("private TranslatorInterface $translator")
        .method("__construct(TranslatorInterface $translator)", constructor)
        .method(
            "getPaymentDescription(PaymentInterface $payment): string",
            get_payment_description,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("translator", args[0].clone())?;
    Ok(Value::Null)
}

/// `getPaymentDescription()`.
fn get_payment_description(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let order = payment.call("getOrder", &[])?;
    this.get("translator")?.call("trans", &[&Value::from("sylius.payum_action.payment.description"), &Value::from(php_array!["%items%" => order.call("getItems", &[])?.call("count", &[])?, "%total%" => php::round(&[&ops::div(&payment.call("getAmount", &[])?, &Value::from(100))?, &Value::from(2)])?])])
}
