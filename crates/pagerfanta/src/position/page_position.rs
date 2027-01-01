//! `PagePosition`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Position/PagePosition.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Position\PagePosition";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Pagerfanta\Position\Position"])
        .property("readonly int $page")
        .method("__construct(int $page)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("page", args[0].clone())?;
    let page = &args[0];
    if ops::less(page, &Value::from(1)) {
        return Err(php::exception(
            r"Pagerfanta\Exception\LessThan1CurrentPageException",
            &[],
        )?);
    }
    Ok(Value::Null)
}
