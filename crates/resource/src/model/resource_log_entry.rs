//! `ResourceLogEntry`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Model/ResourceLogEntry.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Model\ResourceLogEntry";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Gedmo\Loggable\Entity\MappedSuperclass\AbstractLogEntry")
        .implements(&[r"Sylius\Resource\Model\ResourceInterface"])
        .register();
}
