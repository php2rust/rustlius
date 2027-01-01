//! `InStockValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/InventoryBundle/Validator/Constraints/InStockValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\InventoryBundle\Validator\Constraints\InStockValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Inventory\Checker\AvailabilityCheckerInterface",
            r"Symfony\Component\PropertyAccess\PropertyAccessor",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private PropertyAccessor $accessor")
        .property("private AvailabilityCheckerInterface $availabilityChecker")
        .method(
            "__construct(AvailabilityCheckerInterface $availabilityChecker)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("availabilityChecker", args[0].clone())?;
    this.set(
        "accessor",
        call_static(
            r"Symfony\Component\PropertyAccess\PropertyAccess",
            "createPropertyAccessor",
            &[],
        )?,
    )?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\InventoryBundle\Validator\Constraints\InStock"),
    ])?;
    let target = if php::is_int(&[value])?.is_truthy() {
        "property".into()
    } else {
        "class".into()
    };
    let object = if same(&Value::from("property"), &target) {
        this.get("context")?.call("getObject", &[])?
    } else {
        value.clone()
    };
    let stockable = this
        .get("accessor")?
        .call("getValue", &[&object, &constraint.get("stockablePath")?])?;
    if stockable.is_null() {
        return Ok(Value::Null);
    }
    let quantity = if same(&Value::from("class"), &target) {
        this.get("accessor")?
            .call("getValue", &[&object, &constraint.get("quantityPath")?])?
    } else {
        value.clone()
    };
    if quantity.is_null() {
        return Ok(Value::Null);
    }
    if this
        .get("availabilityChecker")?
        .call("isStockSufficient", &[&stockable, &quantity])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    if same(&Value::from("class"), &target) {
        this.get("context")?.call(
            "addViolation",
            &[
                &constraint.get("message")?,
                &Value::from(php_array!["%itemName%" => stockable.call("getInventoryName", &[])?]),
            ],
        )?;
        return Ok(Value::Null);
    }
    this.get("context")?
        .call("addViolation", &[&constraint.get("shortMessage")?])?;
    Ok(Value::Null)
}
