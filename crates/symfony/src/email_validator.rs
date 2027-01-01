//! `EmailValidator` with `RFCValidation`, as the mail sender of the shop
//! uses them. Another validation is refused: nothing here makes one.
//!
//! Upstream: egulias/email-validator EmailValidator.php Validation/RFCValidation.php

use email_validator::EmailValidator;
use email_validator::validation::RfcValidation;
use php_class::prelude::*;
use php2rs_compatibility_tools::value::ops;

/// Registers the classes.
pub fn declare() {
    Class::new(r"Egulias\EmailValidator\Validation\RFCValidation")
        .implements(&[r"Egulias\EmailValidator\Validation\EmailValidation"])
        .register();
    Class::new(r"Egulias\EmailValidator\EmailValidator")
        .method(
            r"isValid(string $email, Egulias\EmailValidator\Validation\RFCValidation $emailValidation): bool",
            |_, args| {
                let email = ops::to_string(&args[0])?;
                let is_valid = EmailValidator::new()
                    .is_valid(email.as_bytes(), &mut RfcValidation::new());
                Ok(is_valid.into())
            },
        )
        .register();
}
