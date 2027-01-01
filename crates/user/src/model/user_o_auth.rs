//! `UserOAuth`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Model/UserOAuth.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\User\Model\UserOAuth";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\User\Model\UserOAuthInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Component\User\Model\UserAwareInterface",
        ])
        .property("protected $id")
        .property("protected $provider")
        .property("protected $identifier")
        .property("protected $accessToken")
        .property("protected $refreshToken")
        .property("protected $user")
        .getter("getId()", "id")
        .getter("getProvider(): ?string", "provider")
        .setter("setProvider(?string $provider): void", "provider")
        .getter("getIdentifier(): ?string", "identifier")
        .setter("setIdentifier(?string $identifier): void", "identifier")
        .getter("getAccessToken(): ?string", "accessToken")
        .setter("setAccessToken(?string $accessToken): void", "accessToken")
        .getter("getUser(): ?UserInterface", "user")
        .setter("setUser(?UserInterface $user): void", "user")
        .getter("getRefreshToken(): ?string", "refreshToken")
        .setter(
            "setRefreshToken(?string $refreshToken): void",
            "refreshToken",
        )
        .register();
}
