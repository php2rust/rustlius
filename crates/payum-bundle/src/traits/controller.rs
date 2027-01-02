//! `ControllerTrait`.
//!
//! Upstream: payum/payum-bundle/Traits/ControllerTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn controller(class: Class) -> Class {
    class.method(
        "static getSubscribedServices(): array",
        get_subscribed_services,
    )
}

/// `getSubscribedServices()`.
fn get_subscribed_services(_: &Value, _: &[Value]) -> Outcome {
    php::array_merge(&[
        &call_static(
            r"Symfony\Bundle\FrameworkBundle\Controller\AbstractController",
            "getSubscribedServices",
            &[],
        )?,
        &Value::from(php_array!["payum" => r"Payum\Core\Payum"]),
    ])
}
