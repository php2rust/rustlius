//! `ProvinceAddressConstraintValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Validator/Constraints/ProvinceAddressConstraintValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AddressingBundle\Validator\Constraints\ProvinceAddressConstraintValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Addressing\Model\AddressInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private RepositoryInterface $countryRepository")
        .property("private RepositoryInterface $provinceRepository")
        .method(
            "__construct(\
                 RepositoryInterface $countryRepository, RepositoryInterface \
                 $provinceRepository)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method(
            "protected isProvinceValid(AddressInterface $address): bool",
            is_province_valid,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("countryRepository", args[0].clone())?;
    this.set("provinceRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    if !value.is_a(r"Sylius\Component\Addressing\Model\AddressInterface") {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "ProvinceAddressConstraintValidator can only validate instances of \
                 \"Sylius\\Component\\Addressing\\Model\\AddressInterface\"",
            )],
        )?);
    }
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\AddressingBundle\Validator\Constraints\ProvinceAddressConstraint",
        ),
    ])?;
    let property_path = this.get("context")?.call("getPropertyPath", &[])?;
    for (_, violation) in
        php::iterator_to_array(&[&this.get("context")?.call("getViolations", &[])?])?.pairs()?
    {
        if php::str_starts_with(&[&violation.call("getPropertyPath", &[])?, &property_path])?
            .is_truthy()
        {
            return Ok(Value::Null);
        }
    }
    if !this.call("isProvinceValid", &[value])?.is_truthy() {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("provinceCode")])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}

/// `isProvinceValid()`.
fn is_province_valid(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let country_code = address.call("getCountryCode", &[])?;
    let country = this.get("countryRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => country_code.clone()])],
    )?;
    if country.is_null() {
        return Ok(Value::from(true));
    }
    if !country.call("hasProvinces", &[])?.is_truthy()
        && !address.call("getProvinceCode", &[])?.is_null()
    {
        return Ok(Value::from(false));
    }
    if !country.call("hasProvinces", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    if address.call("getProvinceCode", &[])?.is_null() {
        return Ok(Value::from(false));
    }
    let province = this.get("provinceRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => address.call("getProvinceCode", &[])?],
        )],
    )?;
    if province.is_null() {
        return Ok(Value::from(false));
    }
    country.call("hasProvince", &[&province])
}
