//! `CorrectOrderAddressValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Validator/Constraints/CorrectOrderAddressValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Validator\Constraints\CorrectOrderAddressValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Core\Model\AddressInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private readonly RepositoryInterface $countryRepository")
        .method(
            "__construct(RepositoryInterface $countryRepository)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method(
            "private validateAddress(\
                 ?AddressInterface $address, CorrectOrderAddress $constraint): void",
            validate_address,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("countryRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Bundle\ApiBundle\Command\Checkout\UpdateCart"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\ApiBundle\Validator\Constraints\CorrectOrderAddress"),
    ])?;
    assert::null_or_is_instance_of(&[
        &value.get("billingAddress")?,
        &Value::from(r"Sylius\Component\Core\Model\AddressInterface"),
    ])?;
    assert::null_or_is_instance_of(&[
        &value.get("shippingAddress")?,
        &Value::from(r"Sylius\Component\Core\Model\AddressInterface"),
    ])?;
    this.call(
        "validateAddress",
        &[&value.get("billingAddress")?, constraint],
    )?;
    this.call(
        "validateAddress",
        &[&value.get("shippingAddress")?, constraint],
    )?;
    Ok(Value::Null)
}

/// `validateAddress()`.
fn validate_address(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let constraint = &args[1];
    if address.is_null() {
        return Ok(Value::Null);
    }
    let country_code = address.call("getCountryCode", &[])?;
    if country_code.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[&constraint.get("addressWithoutCountryCodeCanNotExistMessage")?],
        )?;
        return Ok(Value::Null);
    }
    let country = this.get("countryRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => country_code.clone()])],
    )?;
    if country.is_null() {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("countryCodeNotExistMessage")?,
                &Value::from(php_array!["%countryCode%" => country_code.clone()]),
            ],
        )?;
    }
    Ok(Value::Null)
}
