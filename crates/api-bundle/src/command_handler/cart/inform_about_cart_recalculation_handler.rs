//! `InformAboutCartRecalculationHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Cart/InformAboutCartRecalculationHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Cart\InformAboutCartRecalculationHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Sylius\Bundle\ApiBundle\Command\Cart\InformAboutCartRecalculation"])
        .method(
            "__invoke(InformAboutCartRecalculation $command): void",
            invoke,
        )
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    Err(php::exception(
        r"Sylius\Bundle\ApiBundle\Exception\OrderNoLongerEligibleForPromotion",
        &[&command.get("promotionName")?],
    )?)
}
