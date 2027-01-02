//! `Base`.
//!
//! Upstream: payum/core/Payum/Core/Reply/Base.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Reply\Base";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Payum\Core\Exception\LogicException")
        .implements(&[r"Payum\Core\Reply\ReplyInterface"])
        .register();
}
