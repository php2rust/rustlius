//! `AbstractAdapter`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Sender/Adapter/AbstractAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Sender\Adapter\AbstractAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Sylius\Component\Mailer\Sender\Adapter\AdapterInterface"])
        .import(&[r"Symfony\Component\EventDispatcher\EventDispatcherInterface"])
        .property("protected ?EventDispatcherInterface $dispatcher = null")
        .setter(
            "setEventDispatcher(EventDispatcherInterface $dispatcher): void",
            "dispatcher",
        )
        .register();
}
