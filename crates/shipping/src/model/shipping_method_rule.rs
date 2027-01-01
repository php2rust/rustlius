//! `ShippingMethodRule`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Model/ShippingMethodRule.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Shipping\Model\ShippingMethodRule";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Shipping\Model\ShippingMethodRuleInterface",
            r"Sylius\Component\Shipping\Model\ConfigurableShippingMethodElementInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $type")
        .property("protected $configuration = []")
        .property("protected $shippingMethod")
        .getter("getId()", "id")
        .getter("getType(): ?string", "type")
        .setter("setType(?string $type): void", "type")
        .getter("getConfiguration(): array", "configuration")
        .setter(
            "setConfiguration(array $configuration): void",
            "configuration",
        )
        .getter(
            "getShippingMethod(): ?ShippingMethodInterface",
            "shippingMethod",
        )
        .setter(
            "setShippingMethod(?ShippingMethodInterface $shippingMethod): void",
            "shippingMethod",
        )
        .register();
}
