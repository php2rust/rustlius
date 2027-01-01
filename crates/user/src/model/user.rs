//! `User`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Model/User.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\User\Model\User";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one list, as in the PHP class")]
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\User\Model\UserInterface",
            "Stringable",
            r"Symfony\Component\Security\Core\User\PasswordAuthenticatedUserInterface",
            r"Symfony\Component\Security\Core\User\UserInterface",
            r"Sylius\Resource\Model\ToggleableInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Component\User\Model\CredentialsHolderInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .uses(resource::model::toggleable::toggleable)
        .import(&[
            "DateInterval",
            "DateTimeInterface",
            r"Doctrine\Common\Collections\Collection",
        ])
        .property("protected $id")
        .property("protected $username")
        .property("protected $usernameCanonical")
        .property("protected $password")
        .property("protected $plainPassword")
        .property("protected $lastLogin")
        .property("protected $emailVerificationToken")
        .property("protected $passwordResetToken")
        .property("protected $passwordRequestedAt")
        .property("protected $verifiedAt")
        .property("protected $roles = ['ROLE_USER']")
        .property("protected $oauthAccounts")
        .property("protected $email")
        .property("protected $emailCanonical")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getEmail(): ?string", "email")
        .setter("setEmail(?string $email): void", "email")
        .getter("getEmailCanonical(): ?string", "emailCanonical")
        .setter(
            "setEmailCanonical(?string $emailCanonical): void",
            "emailCanonical",
        )
        .getter("getUsername(): ?string", "username")
        .setter("setUsername(?string $username): void", "username")
        .getter("getUsernameCanonical(): ?string", "usernameCanonical")
        .setter(
            "setUsernameCanonical(?string $usernameCanonical): void",
            "usernameCanonical",
        )
        .method("getUserIdentifier(): string", get_user_identifier)
        .getter("getPlainPassword(): ?string", "plainPassword")
        .setter(
            "setPlainPassword(?string $plainPassword): void",
            "plainPassword",
        )
        .getter("getPassword(): ?string", "password")
        .setter("setPassword(?string $encodedPassword): void", "password")
        .getter("getLastLogin(): ?DateTimeInterface", "lastLogin")
        .setter("setLastLogin(?DateTimeInterface $time): void", "lastLogin")
        .getter(
            "getEmailVerificationToken(): ?string",
            "emailVerificationToken",
        )
        .setter(
            "setEmailVerificationToken(?string $verificationToken): void",
            "emailVerificationToken",
        )
        .getter("getPasswordResetToken(): ?string", "passwordResetToken")
        .setter(
            "setPasswordResetToken(?string $passwordResetToken): void",
            "passwordResetToken",
        )
        .method("hasRole(string $role): bool", has_role)
        .method("addRole(string $role): void", add_role)
        .method("removeRole(string $role): void", remove_role)
        .getter("getRoles(): array", "roles")
        .method(
            "isPasswordRequestNonExpired(DateInterval $ttl): bool",
            is_password_request_non_expired,
        )
        .getter(
            "getPasswordRequestedAt(): ?DateTimeInterface",
            "passwordRequestedAt",
        )
        .setter(
            "setPasswordRequestedAt(?DateTimeInterface $date): void",
            "passwordRequestedAt",
        )
        .method("isVerified(): bool", is_verified)
        .getter("getVerifiedAt(): ?DateTimeInterface", "verifiedAt")
        .setter(
            "setVerifiedAt(?DateTimeInterface $verifiedAt): void",
            "verifiedAt",
        )
        .method("eraseCredentials(): void", erase_credentials)
        .getter("getOAuthAccounts(): Collection", "oauthAccounts")
        .method(
            "getOAuthAccount(string $provider): ?UserOAuthInterface",
            get_o_auth_account,
        )
        .method(
            "addOAuthAccount(UserOAuthInterface $oauth): void",
            add_o_auth_account,
        )
        .method("__serialize(): array", serialize)
        .method("__unserialize(array $data): void", unserialize)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("oauthAccounts", collection::empty())?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    this.set("enabled", Value::from(false))?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getUsername", &[])?)
}

/// `getUserIdentifier()`.
fn get_user_identifier(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.get("usernameCanonical")?)
}

/// `hasRole()`.
fn has_role(this: &Value, args: &[Value]) -> Outcome {
    let role = &args[0];
    php::in_array(&[
        &php::strtoupper(&[role])?,
        &this.call("getRoles", &[])?,
        &Value::from(true),
    ])
}

/// `addRole()`.
fn add_role(this: &Value, args: &[Value]) -> Outcome {
    let mut role = args[0].clone();
    role = php::strtoupper(&[&role])?;
    if !php::in_array(&[&role, &this.get("roles")?, &Value::from(true)])?.is_truthy() {
        this.assign_item("roles", &[None], role)?;
    }
    Ok(Value::Null)
}

/// `removeRole()`.
fn remove_role(this: &Value, args: &[Value]) -> Outcome {
    let role = &args[0];
    let key = php::array_search(&[
        &php::strtoupper(&[role])?,
        &this.get("roles")?,
        &Value::from(true),
    ])?;
    if !same(&Value::from(false), &key) {
        this.unset_item("roles", &key)?;
        this.set("roles", php::array_values(&[&this.get("roles")?])?)?;
    }
    Ok(Value::Null)
}

/// `isPasswordRequestNonExpired()`.
fn is_password_request_non_expired(this: &Value, args: &[Value]) -> Outcome {
    let ttl = &args[0];
    if this.get("passwordRequestedAt")?.is_null() {
        return Ok(Value::from(false));
    }
    let threshold = construct("DateTime", &[])?;
    threshold.call("sub", &[ttl])?;
    Ok(Value::from(!ops::less(
        &this.get("passwordRequestedAt")?,
        &threshold,
    )))
}

/// `isVerified()`.
fn is_verified(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("verifiedAt")?.is_null()))
}

/// `eraseCredentials()`.
fn erase_credentials(this: &Value, _: &[Value]) -> Outcome {
    this.set("plainPassword", Value::Null)?;
    Ok(Value::Null)
}

/// `getOAuthAccount()`.
fn get_o_auth_account(this: &Value, args: &[Value]) -> Outcome {
    let provider = &args[0];
    if this.get("oauthAccounts")?.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let filtered = this.get("oauthAccounts")?.call(
        "filter",
        &[&{
            let provider = provider.clone();
            php::closure(move |args| {
                let oauth = &args[0];
                Ok(Value::from(same(
                    &provider,
                    &oauth.call("getProvider", &[])?,
                )))
            })
        }],
    )?;
    if filtered.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    filtered.call("current", &[])
}

/// `addOAuthAccount()`.
fn add_o_auth_account(this: &Value, args: &[Value]) -> Outcome {
    let oauth = &args[0];
    if !this
        .get("oauthAccounts")?
        .call("contains", &[oauth])?
        .is_truthy()
    {
        this.get("oauthAccounts")?.call("add", &[oauth])?;
        oauth.call("setUser", &[this])?;
    }
    Ok(Value::Null)
}

/// `__serialize()`.
fn serialize(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        this.get("password")?,
        this.get("usernameCanonical")?,
        this.get("username")?,
        this.get("enabled")?,
        this.get("id")?
    ]))
}

/// `__unserialize()`.
fn unserialize(this: &Value, args: &[Value]) -> Outcome {
    let mut data = args[0].clone();
    data = php::array_merge(&[
        &data,
        &php::array_fill(&[&Value::from(0), &Value::from(2), &Value::Null])?,
    ])?;
    let list = data;
    this.set("password", list.item(&Value::from(0))?)?;
    this.set("usernameCanonical", list.item(&Value::from(1))?)?;
    this.set("username", list.item(&Value::from(2))?)?;
    this.set("enabled", list.item(&Value::from(3))?)?;
    this.set("id", list.item(&Value::from(4))?)?;
    Ok(Value::Null)
}
