//! `AdminUser`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/AdminUser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\AdminUser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\User\Model\User")
        .implements(&[
            r"Sylius\Component\Core\Model\AdminUserInterface",
            r"Symfony\Component\Security\Core\User\EquatableInterface",
            r"Sylius\Component\Core\Model\ImageAwareInterface",
        ])
        .import(&[r"Symfony\Component\Security\Core\User\UserInterface"])
        .property("protected $firstName")
        .property("protected $lastName")
        .property("protected $localeCode")
        .property("protected $avatar")
        .method("__construct()", constructor)
        .getter("getFirstName(): ?string", "firstName")
        .setter("setFirstName(?string $firstName): void", "firstName")
        .getter("getLastName(): ?string", "lastName")
        .setter("setLastName(?string $lastName): void", "lastName")
        .getter("getLocaleCode(): ?string", "localeCode")
        .setter("setLocaleCode(?string $code): void", "localeCode")
        .getter("getImage(): ?ImageInterface", "avatar")
        .method("setImage(?ImageInterface $image): void", set_image)
        .method("getAvatar(): ?ImageInterface", get_avatar)
        .method("setAvatar(?ImageInterface $avatar): void", set_avatar)
        .method("hasAdministrationAccess(): bool", has_administration_access)
        .method(
            "setAdministrationAccess(bool $administrationAccess): void",
            set_administration_access,
        )
        .method("hasApiAccess(): bool", has_api_access)
        .method("setApiAccess(bool $apiAccess): void", set_api_access)
        .method("isEqualTo(UserInterface $user): bool", is_equal_to)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(r"Sylius\Component\User\Model\User", "__construct", &[])?;
    this.set(
        "roles",
        Value::from(php_array!["ROLE_ADMINISTRATION_ACCESS"]),
    )?;
    Ok(Value::Null)
}

/// `setImage()`.
fn set_image(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    match image.clone() {
        Value::Null => Value::Null,
        object => object.call("setOwner", &[this])?,
    };
    this.set("avatar", image.clone())?;
    Ok(Value::Null)
}

/// `getAvatar()`.
fn get_avatar(this: &Value, _: &[Value]) -> Outcome {
    this.call("getImage", &[])
}

/// `setAvatar()`.
fn set_avatar(this: &Value, args: &[Value]) -> Outcome {
    let avatar = &args[0];
    this.call("setImage", &[avatar])?;
    Ok(Value::Null)
}

/// `hasAdministrationAccess()`.
fn has_administration_access(this: &Value, _: &[Value]) -> Outcome {
    this.call("hasRole", &[&Value::from("ROLE_ADMINISTRATION_ACCESS")])
}

/// `setAdministrationAccess()`.
fn set_administration_access(this: &Value, args: &[Value]) -> Outcome {
    let administration_access = &args[0];
    if administration_access.is_truthy() {
        this.call("addRole", &[&Value::from("ROLE_ADMINISTRATION_ACCESS")])?;
    } else {
        this.call("removeRole", &[&Value::from("ROLE_ADMINISTRATION_ACCESS")])?;
    }
    Ok(Value::Null)
}

/// `hasApiAccess()`.
fn has_api_access(this: &Value, _: &[Value]) -> Outcome {
    this.call("hasRole", &[&Value::from("ROLE_API_ACCESS")])
}

/// `setApiAccess()`.
fn set_api_access(this: &Value, args: &[Value]) -> Outcome {
    let api_access = &args[0];
    if api_access.is_truthy() {
        this.call("addRole", &[&Value::from("ROLE_API_ACCESS")])?;
    } else {
        this.call("removeRole", &[&Value::from("ROLE_API_ACCESS")])?;
    }
    Ok(Value::Null)
}

/// `isEqualTo()`.
fn is_equal_to(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    Ok(Value::from(
        user.is_a(r"Sylius\Component\Core\Model\AdminUserInterface")
            && same(&this.call("isEnabled", &[])?, &user.call("isEnabled", &[])?),
    ))
}
