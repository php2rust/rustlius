//! `StateMachineExecutionException`.
//!
//! Upstream: sylius/sylius src/Sylius/Abstraction/StateMachine/src/Exception/StateMachineExecutionException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Abstraction\StateMachine\Exception\StateMachineExecutionException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends("RuntimeException").register();
}
