//! `GetToken`.
//!
//! Upstream: payum/core/Payum/Core/Request/GetToken.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\GetToken";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Payum\Core\Security\TokenInterface"])
        .property("private $hash")
        .property("private $token")
        .setter("__construct($hash)", "hash")
        .getter("getHash()", "hash")
        .getter("getToken()", "token")
        .setter("setToken(TokenInterface $token)", "token")
        .register();
}
