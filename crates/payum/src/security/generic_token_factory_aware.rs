//! `GenericTokenFactoryAwareTrait`.
//!
//! Upstream: payum/core/Payum/Core/Security/GenericTokenFactoryAwareTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn generic_token_factory_aware(class: Class) -> Class {
    class.property("protected $tokenFactory").setter(
        "setGenericTokenFactory(\
                 ?\\Payum\\Core\\Security\\GenericTokenFactoryInterface $genericTokenFactory = \
                 null)",
        "tokenFactory",
    )
}
