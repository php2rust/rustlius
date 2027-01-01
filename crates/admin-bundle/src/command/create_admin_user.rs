//! `CreateAdminUser`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Command/CreateAdminUser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Command\CreateAdminUser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private string $email")
        .property("private string $username")
        .property("private ?string $firstName")
        .property("private ?string $lastName")
        .property("private string $plainPassword")
        .property("private string $localeCode")
        .property("private bool $enabled")
        .property("private bool $administrationAccess")
        .property("private bool $apiAccess")
        .method(
            "__construct(\
                 string $email, string $username, ?string $firstName, ?string $lastName, string \
                 $plainPassword, string $localeCode, bool $enabled, bool $administrationAccess \
                 = true, bool $apiAccess = false)",
            constructor,
        )
        .getter("getEmail(): string", "email")
        .getter("getUsername(): string", "username")
        .getter("getPlainPassword(): string", "plainPassword")
        .getter("getFirstName(): ?string", "firstName")
        .getter("getLastName(): ?string", "lastName")
        .getter("getLocaleCode(): string", "localeCode")
        .getter("isEnabled(): bool", "enabled")
        .getter("hasAdministrationAccess(): bool", "administrationAccess")
        .getter("hasApiAccess(): bool", "apiAccess")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("email", args[0].clone())?;
    this.set("username", args[1].clone())?;
    this.set("firstName", args[2].clone())?;
    this.set("lastName", args[3].clone())?;
    this.set("plainPassword", args[4].clone())?;
    this.set("localeCode", args[5].clone())?;
    this.set("enabled", args[6].clone())?;
    this.set("administrationAccess", args[7].clone())?;
    this.set("apiAccess", args[8].clone())?;
    Ok(Value::Null)
}
