//! Random texts for the addresses of the payments.
//!
//! Upstream: payum/core Payum/Core/Security/Util/Random.php

use php_class::prelude::*;
use php2rs_compatibility_tools::value::{base64, random};

/// `Random::generateToken()`: 32 random bytes as a text that is safe in an
/// address.
pub fn generate_token() -> Outcome {
    let text = base64::encode(&random::random_bytes(32)?)
        .replace('+', "-")
        .replace('/', "_");
    Ok(text.trim_end_matches('=').into())
}
