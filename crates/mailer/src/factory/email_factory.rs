//! `EmailFactory`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Factory/EmailFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Factory\EmailFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Mailer\Factory\EmailFactoryInterface"])
        .import(&[r"Sylius\Component\Mailer\Model\EmailInterface"])
        .method("createNew(): EmailInterface", create_new)
        .register();
}

/// `createNew()`.
fn create_new(_: &Value, _: &[Value]) -> Outcome {
    construct(r"Sylius\Component\Mailer\Model\Email", &[])
}
