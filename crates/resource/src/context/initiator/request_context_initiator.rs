//! `RequestContextInitiator`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Context/Initiator/RequestContextInitiator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Context\Initiator\RequestContextInitiator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Context\Initiator\RequestContextInitiatorInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .method(
            "initializeContext(Request $request): Context",
            initialize_context,
        )
        .register();
}

/// `initializeContext()`.
fn initialize_context(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    construct(
        r"Sylius\Resource\Context\Context",
        &[&construct(
            r"Sylius\Resource\Context\Option\RequestOption",
            &[request],
        )?],
    )
}
