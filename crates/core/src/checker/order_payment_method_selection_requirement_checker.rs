//! `OrderPaymentMethodSelectionRequirementChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Checker/OrderPaymentMethodSelectionRequirementChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Core\Checker\OrderPaymentMethodSelectionRequirementChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Checker\OrderPaymentMethodSelectionRequirementCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Payment\Resolver\PaymentMethodsResolverInterface",
        ])
        .property("private PaymentMethodsResolverInterface $paymentMethodsResolver")
        .method(
            "__construct(PaymentMethodsResolverInterface $paymentMethodsResolver)",
            constructor,
        )
        .method(
            "isPaymentMethodSelectionRequired(OrderInterface $order): bool",
            is_payment_method_selection_required,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodsResolver", args[0].clone())?;
    Ok(Value::Null)
}

/// `isPaymentMethodSelectionRequired()`.
fn is_payment_method_selection_required(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if !ops::less(&Value::from(0), &order.call("getTotal", &[])?) {
        return Ok(Value::from(false));
    }
    if !order
        .call("getChannel", &[])?
        .call("isSkippingPaymentStepAllowed", &[])?
        .is_truthy()
        || order
            .call("getPayments", &[])?
            .call("isEmpty", &[])?
            .is_truthy()
    {
        return Ok(Value::from(true));
    }
    for (_, payment) in order.call("getPayments", &[])?.pairs()? {
        let supported_methods = this
            .get("paymentMethodsResolver")?
            .call("getSupportedMethods", &[&payment])?;
        if !same(&php::count(&[&supported_methods])?, &Value::from(1)) {
            return Ok(Value::from(true));
        }
        let current_method = payment.call("getMethod", &[])?;
        if !current_method.is_null()
            && !php::in_array(&[&current_method, &supported_methods, &Value::from(true)])?
                .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
