//! `ActionGroup`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/ActionGroup/ActionGroup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\ActionGroup\ActionGroup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Builder\ActionGroup\ActionGroupInterface"])
        .register();
}
