//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\UserBundle\Mailer\Emails",
        &[],
        &[
            ("RESET_PASSWORD_TOKEN", Value::from("reset_password_token")),
            (
                "EMAIL_VERIFICATION_TOKEN",
                Value::from("verification_token"),
            ),
        ],
    );
    constants(
        r"Sylius\Bundle\UserBundle\UserEvents",
        &[],
        &[
            (
                "REQUEST_RESET_PASSWORD_TOKEN",
                Value::from("sylius.user.password_reset.request.token"),
            ),
            (
                "REQUEST_VERIFICATION_TOKEN",
                Value::from("sylius.user.email_verification.token"),
            ),
            (
                "PRE_EMAIL_VERIFICATION",
                Value::from("sylius.user.pre_email_verification"),
            ),
            (
                "POST_EMAIL_VERIFICATION",
                Value::from("sylius.user.post_email_verification"),
            ),
            (
                "PRE_PASSWORD_RESET",
                Value::from("sylius.user.pre_password_reset"),
            ),
            (
                "POST_PASSWORD_RESET",
                Value::from("sylius.user.post_password_reset"),
            ),
            (
                "PRE_PASSWORD_CHANGE",
                Value::from("sylius.user.pre_password_change"),
            ),
            (
                "POST_PASSWORD_CHANGE",
                Value::from("sylius.user.post_password_change"),
            ),
            (
                "SECURITY_IMPERSONATE",
                Value::from("sylius.user.security.impersonate"),
            ),
            (
                "SECURITY_IMPLICIT_LOGIN",
                Value::from("sylius.user.security.implicit_login"),
            ),
        ],
    );
}
