//! `TaxonParentRelationValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Validator/Constraints/TaxonParentRelationValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\TaxonomyBundle\Validator\Constraints\TaxonParentRelationValidator";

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
        &Value::from(r"Sylius\Bundle\TaxonomyBundle\Validator\Constraints\TaxonParentRelation"),
    ])?;
    if !value.is_a(r"Sylius\Component\Taxonomy\Model\TaxonInterface") {
        return Ok(Value::Null);
    }
    let taxon = value.clone();
    let parent = taxon.call("getParent", &[])?;
    if parent.is_null() {
        return Ok(Value::Null);
    }
    if same(&parent, &taxon) {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("parent")])?
            .call("addViolation", &[])?;
        return Ok(Value::Null);
    }
    if !taxon.call("getId", &[])?.is_null()
        && !parent.call("getId", &[])?.is_null()
        && same(&taxon.call("getId", &[])?, &parent.call("getId", &[])?)
    {
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&Value::from("parent")])?
            .call("addViolation", &[])?;
        return Ok(Value::Null);
    }
    let mut current = parent.call("getParent", &[])?;
    while !current.is_null() {
        if same(&current, &taxon) {
            this.get("context")?
                .call("buildViolation", &[&constraint.get("message")?])?
                .call("atPath", &[&Value::from("parent")])?
                .call("addViolation", &[])?;
            return Ok(Value::Null);
        }
        current = current.call("getParent", &[])?;
    }
    Ok(Value::Null)
}
