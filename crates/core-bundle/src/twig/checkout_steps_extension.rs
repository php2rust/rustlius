//! `CheckoutStepsExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig/CheckoutStepsExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Twig\CheckoutStepsExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Twig\Extension\AbstractExtension")
.import(&[r"Sylius\Component\Core\Checker\OrderPaymentMethodSelectionRequirementCheckerInterface", r"Sylius\Component\Core\Checker\OrderShippingMethodSelectionRequirementCheckerInterface"])
.property("private readonly OrderPaymentMethodSelectionRequirementCheckerInterface $orderPaymentMethodSelectionRequirementChecker")
.property("private readonly OrderShippingMethodSelectionRequirementCheckerInterface $orderShippingMethodSelectionRequirementChecker")
.method("__construct(\
                 OrderPaymentMethodSelectionRequirementCheckerInterface \
                 $orderPaymentMethodSelectionRequirementChecker, \
                 OrderShippingMethodSelectionRequirementCheckerInterface \
                 $orderShippingMethodSelectionRequirementChecker)", constructor)
.method("getFunctions(): array", get_functions)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set(
        "orderPaymentMethodSelectionRequirementChecker",
        args[0].clone(),
    )?;
    this.set(
        "orderShippingMethodSelectionRequirementChecker",
        args[1].clone(),
    )?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_is_shipping_required"),
                &Value::from(php_array![
                    this.get("orderShippingMethodSelectionRequirementChecker")?,
                    "isShippingMethodSelectionRequired"
                ])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_is_payment_required"),
                &Value::from(php_array![
                    this.get("orderPaymentMethodSelectionRequirementChecker")?,
                    "isPaymentMethodSelectionRequired"
                ])
            ]
        )?
    ]))
}
