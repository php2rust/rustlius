//! `Customer`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Customer/Model/Customer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Customer\Model\Customer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Customer\Model\CustomerInterface",
            "Stringable",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&["DateTimeInterface"])
        .property("protected $id")
        .property("protected $email")
        .property("protected $emailCanonical")
        .property("protected $firstName")
        .property("protected $lastName")
        .property("protected $birthday")
        .property("protected $gender = 'u'")
        .property("protected $group")
        .property("protected $phoneNumber")
        .property("protected $subscribedToNewsletter = false")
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
        .method("getFullName(): string", get_full_name)
        .method("getNameOrEmail(): string", get_name_or_email)
        .getter("getFirstName(): ?string", "firstName")
        .setter("setFirstName(?string $firstName): void", "firstName")
        .getter("getLastName(): ?string", "lastName")
        .setter("setLastName(?string $lastName): void", "lastName")
        .getter("getBirthday(): ?DateTimeInterface", "birthday")
        .setter(
            "setBirthday(?DateTimeInterface $birthday): void",
            "birthday",
        )
        .getter("getGender(): string", "gender")
        .setter("setGender(?string $gender): void", "gender")
        .method("isMale(): bool", is_male)
        .method("isFemale(): bool", is_female)
        .getter("getGroup(): ?CustomerGroupInterface", "group")
        .setter("setGroup(?CustomerGroupInterface $group): void", "group")
        .getter("getPhoneNumber(): ?string", "phoneNumber")
        .setter("setPhoneNumber(?string $phoneNumber): void", "phoneNumber")
        .getter("isSubscribedToNewsletter(): bool", "subscribedToNewsletter")
        .setter(
            "setSubscribedToNewsletter(bool $subscribedToNewsletter): void",
            "subscribedToNewsletter",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getEmail", &[])?)
}

/// `getFullName()`.
fn get_full_name(this: &Value, _: &[Value]) -> Outcome {
    php::trim(&[&php::sprintf(&[
        &Value::from("%s %s"),
        &this.get("firstName")?,
        &this.get("lastName")?,
    ])?])
}

/// `getNameOrEmail()`.
fn get_name_or_email(this: &Value, _: &[Value]) -> Outcome {
    let full_name = this.call("getFullName", &[])?;
    if !same(&Value::from(""), &full_name) && !this.get("email")?.is_null() {
        return php::sprintf(&[&Value::from("%s (%s)"), &full_name, &this.get("email")?]);
    }
    if !same(&Value::from(""), &full_name) {
        return Ok(full_name);
    }
    php::strval(&this.get("email")?)
}

/// `isMale()`.
fn is_male(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(&Value::from("m"), &this.get("gender")?)))
}

/// `isFemale()`.
fn is_female(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(&Value::from("f"), &this.get("gender")?)))
}
