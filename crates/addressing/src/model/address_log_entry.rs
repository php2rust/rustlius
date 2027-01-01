//! `AddressLogEntry`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Model/AddressLogEntry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Model\AddressLogEntry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Model\ResourceLogEntry")
        .register();
}
