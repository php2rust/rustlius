//! `ClaimedByGatewayCheckerTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Payment/ClaimedByGatewayCheckerTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn claimed_by_gateway_checker(class: Class) -> Class {
    class.method(
        "private isClaimedByGateway(\
                 \\Sylius\\Component\\Payment\\Model\\PaymentInterface $payment): bool",
        is_claimed_by_gateway,
    )
}

/// `isClaimedByGateway()`.
fn is_claimed_by_gateway(_: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let claiming_actions = Value::from(php_array!["capture", "authorize"]);
    let non_claiming_states = Value::from(php_array!["new", "failed", "cancelled"]);
    let claiming_payment_requests = payment.call("getPaymentRequests", &[])?.call(
        "filter",
        &[&{
            let claiming_actions = claiming_actions.clone();
            let non_claiming_states = non_claiming_states.clone();
            php::closure(move |args| {
                let payment_request = &args[0];
                Ok(Value::from(
                    php::in_array(&[
                        &payment_request.call("getAction", &[])?,
                        &claiming_actions,
                        &Value::from(true),
                    ])?
                    .is_truthy()
                        && !php::in_array(&[
                            &payment_request.call("getState", &[])?,
                            &non_claiming_states,
                            &Value::from(true),
                        ])?
                        .is_truthy(),
                ))
            })
        }],
    )?;
    Ok(Value::from(
        !claiming_payment_requests.call("isEmpty", &[])?.is_truthy(),
    ))
}
