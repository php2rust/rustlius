//! `ExecuteEvent`.
//!
//! Upstream: payum/payum-bundle/Event/ExecuteEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Event\ExecuteEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .import(&[r"Payum\Core\Extension\Context"])
        .property("protected $context")
        .setter("__construct(Context $context)", "context")
        .getter("getContext()", "context")
        .register();
}
