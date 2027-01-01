//! `OrderSequence`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/OrderSequence.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\OrderSequence";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Order\Model\OrderSequence")
        .implements(&[
            r"Sylius\Component\Core\Model\OrderSequenceInterface",
            r"Sylius\Resource\Model\VersionedInterface",
        ])
        .property("protected $version = 1")
        .getter("getVersion(): ?int", "version")
        .setter("setVersion(?int $version): void", "version")
        .register();
}
