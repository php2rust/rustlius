//! `UniqueWithinCollectionConstraintValidator`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Validator/UniqueWithinCollectionConstraintValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ResourceBundle\Validator\UniqueWithinCollectionConstraintValidator";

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
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\ResourceBundle\Validator\Constraints\UniqueWithinCollectionConstraint",
        ),
    ])?;
    let property_accessor = call_static(
        r"Symfony\Component\PropertyAccess\PropertyAccess",
        "createPropertyAccessor",
        &[],
    )?;
    let mut collection_of_entities_codes = Value::from(PhpArray::new());
    for (key, entity) in value.pairs()? {
        let checking_attribute =
            property_accessor.call("getValue", &[&entity, &constraint.get("attributePath")?])?;
        if checking_attribute.is_null() {
            continue;
        }
        if !php::array_key_exists(&[&checking_attribute, &collection_of_entities_codes])?
            .is_truthy()
        {
            php::assign(
                &mut collection_of_entities_codes,
                &[Some(checking_attribute.clone())],
                key.clone(),
            )?;
            continue;
        }
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call(
                "atPath",
                &[&php::sprintf(&[
                    &Value::from("[%d].%s"),
                    &key,
                    &constraint.get("attributePath")?,
                ])?],
            )?
            .call("addViolation", &[])?;
        if !same(
            &Value::from(false),
            &collection_of_entities_codes.item(&checking_attribute)?,
        ) {
            this.get("context")?
                .call("buildViolation", &[&constraint.get("message")?])?
                .call(
                    "atPath",
                    &[&php::sprintf(&[
                        &Value::from("[%d].%s"),
                        &collection_of_entities_codes.item(&checking_attribute)?,
                        &constraint.get("attributePath")?,
                    ])?],
                )?
                .call("addViolation", &[])?;
            php::assign(
                &mut collection_of_entities_codes,
                &[Some(checking_attribute.clone())],
                Value::from(false),
            )?;
        }
    }
    Ok(Value::Null)
}
