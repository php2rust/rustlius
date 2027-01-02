//! `RequestTokenVerifier`.
//!
//! Upstream: payum/core/Payum/Core/Security/Util/RequestTokenVerifier.php

use php_class::prelude::*;

use crate::security::uri;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Security\Util\RequestTokenVerifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method("static isValid($requestUri, $tokenUri)", is_valid)
        .register();
}

/// `isValid()`.
fn is_valid(_: &Value, args: &[Value]) -> Outcome {
    let request = uri::decoded_path(&args[0].text()?)?;
    Ok((request == uri::decoded_path(&args[1].text()?)?).into())
}
