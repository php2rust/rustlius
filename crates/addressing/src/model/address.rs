//! `Address`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Model/Address.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Model\Address";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Addressing\Model\AddressInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .property("protected $id")
        .property("protected $firstName")
        .property("protected $lastName")
        .property("protected $phoneNumber")
        .property("protected $company")
        .property("protected $countryCode")
        .property("protected $provinceCode")
        .property("protected $provinceName")
        .property("protected $street")
        .property("protected $city")
        .property("protected $postcode")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getFirstName(): ?string", "firstName")
        .setter("setFirstName(?string $firstName): void", "firstName")
        .getter("getLastName(): ?string", "lastName")
        .setter("setLastName(?string $lastName): void", "lastName")
        .method("getFullName(): string", get_full_name)
        .getter("getPhoneNumber(): ?string", "phoneNumber")
        .setter("setPhoneNumber(?string $phoneNumber): void", "phoneNumber")
        .getter("getCompany(): ?string", "company")
        .setter("setCompany(?string $company): void", "company")
        .getter("getCountryCode(): ?string", "countryCode")
        .method(
            "setCountryCode(?string $countryCode): void",
            set_country_code,
        )
        .getter("getProvinceCode(): ?string", "provinceCode")
        .setter(
            "setProvinceCode(?string $provinceCode): void",
            "provinceCode",
        )
        .getter("getProvinceName(): ?string", "provinceName")
        .setter(
            "setProvinceName(?string $provinceName): void",
            "provinceName",
        )
        .getter("getStreet(): ?string", "street")
        .setter("setStreet(?string $street): void", "street")
        .getter("getCity(): ?string", "city")
        .setter("setCity(?string $city): void", "city")
        .getter("getPostcode(): ?string", "postcode")
        .setter("setPostcode(?string $postcode): void", "postcode")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `getFullName()`.
fn get_full_name(this: &Value, _: &[Value]) -> Outcome {
    php::trim(&[&php::sprintf(&[
        &Value::from("%s %s"),
        &this.get("firstName")?,
        &this.get("lastName")?,
    ])?])
}

/// `setCountryCode()`.
fn set_country_code(this: &Value, args: &[Value]) -> Outcome {
    let country_code = &args[0];
    if country_code.is_null() {
        this.set("provinceCode", Value::Null)?;
    }
    this.set("countryCode", country_code.clone())?;
    Ok(Value::Null)
}
