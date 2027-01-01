//! `Code`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/Code.php

use std::sync::Arc;

use php_class::Class;
use symfony_validator::constraints::NAMESPACE;
use symfony_validator::constraints::arguments::{Arguments, Signature, new_constraint, register};
use symfony_validator::constraints::compound::Compound;
use symfony_validator::{ConstraintRef, Error};

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Validator\Constraints\Code";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(Compound::CLASS).register();
    let signature = Signature {
        class: CLASS,
        parameters: &["options", "groups", "payload"],
        required: 0,
    };
    register(signature, |arguments| {
        let code = Compound::new(CLASS, constraints()?, arguments.common()?)?;
        Ok(Arc::new(code))
    });
}

/// `getConstraints()`.
fn constraints() -> Result<Vec<ConstraintRef>, Error> {
    let constraint =
        |class: &str, arguments| new_constraint(&format!("{NAMESPACE}{class}"), arguments);
    let named = |name: &str, value: &str| Arguments::new().named(name, value.into());
    Ok(vec![
        constraint("NotBlank", named("message", "sylius.code.not_blank"))?,
        constraint("Type", Arguments::positional(["string".into()]))?,
        constraint(
            "Regex",
            named("pattern", r"/^[\w-]*$/").named("message", "sylius.code.invalid".into()),
        )?,
    ])
}
