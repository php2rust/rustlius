//! `UniqueProvinceCollectionValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Validator/Constraints/UniqueProvinceCollectionValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AddressingBundle\Validator\Constraints\UniqueProvinceCollectionValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[r"Symfony\Component\Validator\Constraint"])
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::all_is_instance_of(&[
        value,
        &Value::from(r"Sylius\Component\Addressing\Model\ProvinceInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\AddressingBundle\Validator\Constraints\UniqueProvinceCollection",
        ),
    ])?;
    if value.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let provinces_with_any_required_data = value.call(
        "filter",
        &[&php::closure(move |args| {
            let province = &args[0];
            Ok(Value::from(
                !province.call("getCode", &[])?.is_null()
                    || !province.call("getName", &[])?.is_null(),
            ))
        })],
    )?;
    let mut codes = Value::from(PhpArray::new());
    let mut names = Value::from(PhpArray::new());
    for (_, province) in provinces_with_any_required_data.pairs()? {
        let code = province.call("getCode", &[])?;
        let name = province.call("getName", &[])?;
        if (!code.is_null() && php::in_array(&[&code, &codes])?.is_truthy())
            || (!name.is_null() && php::in_array(&[&name, &names])?.is_truthy())
        {
            this.get("context")?
                .call("addViolation", &[&constraint.get("message")?])?;
            return Ok(Value::Null);
        }
        php::assign(&mut codes, &[None], code.clone())?;
        php::assign(&mut names, &[None], name.clone())?;
    }
    Ok(Value::Null)
}
