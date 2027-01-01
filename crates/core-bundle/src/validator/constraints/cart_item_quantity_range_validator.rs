//! `CartItemQuantityRangeValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/CartItemQuantityRangeValidator.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Key, Value};
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_validator::Error;
use symfony_validator::constraint::Constraint;
use symfony_validator::constraint_validator::ConstraintValidatorInterface;
use symfony_validator::constraints::range::RangeValidator;
use symfony_validator::context::execution_context::ExecutionContext;
use symfony_validator::dependency_injection::ConstraintValidatorObject;

use super::cart_item_quantity_range::{self, CartItemQuantityRange};

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\CartItemQuantityRangeValidator";

/// The validator with `$orderItemQuantityModifierLimit`.
struct CartItemQuantityRangeValidator {
    limit: Value,
}

impl ConstraintValidatorInterface for CartItemQuantityRangeValidator {
    fn validate(
        &self,
        value: &Value,
        constraint: &dyn Constraint,
        context: &mut ExecutionContext,
    ) -> Result<(), Error> {
        let Some(constraint) = constraint.downcast_ref::<CartItemQuantityRange>() else {
            return Err(Error::unexpected_constraint(
                constraint.class(),
                cart_item_quantity_range::CLASS,
            ));
        };
        let mut range = constraint.range.clone();
        range.max = self.limit.clone();
        RangeValidator::default().validate(value, &range, context)
    }
}

/// Gives the constructor of the class to the container.
pub fn register_class(classes: &mut ClassRegistry) {
    let class = ClassMetadata::class(CLASS).with_constructor(|arguments| {
        let limit = arguments
            .get(&Key::Int(1))
            .or_else(|| arguments.get(&Key::from("orderItemQuantityModifierLimit")));
        let validator = CartItemQuantityRangeValidator {
            limit: limit.cloned().unwrap_or_default(),
        };
        Ok(ConstraintValidatorObject::value(CLASS, Arc::new(validator)))
    });
    classes.add_implementation(class);
}
