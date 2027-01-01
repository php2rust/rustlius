//! `Constraint` and `ConstraintValidator`, which the constraints and the
//! validators of the shop extend.
//!
//! Upstream: symfony/validator Constraint.php ConstraintValidator.php

use php_class::prelude::*;
use symfony_validator::constraint::CLASS as CONSTRAINT;
use symfony_validator::constraint_validator::{Format, format_value, format_values};
use symfony_validator::constraints::object_constraint_validator::INTERFACE;

/// `ConstraintValidator::class`.
const VALIDATOR: &str = r"Symfony\Component\Validator\ConstraintValidator";

/// Registers the classes.
pub fn declare() {
    Class::new(CONSTRAINT)
        .property("public mixed $payload")
        .property("public ?array $groups = null")
        .method(
            "__construct(mixed $options = null, ?array $groups = null, mixed $payload = null)",
            |this, args| {
                this.set("groups", args[1].clone())?;
                this.set("payload", args[2].clone())?;
                Ok(Value::Null)
            },
        )
        .method("validatedBy(): string", |this, _| {
            php::concat(&[&php::class_of(this), &"Validator".into()])
        })
        .method("getTargets(): string|array", |_, _| Ok("property".into()))
        .register();
    Class::new(VALIDATOR)
        .implements(&[INTERFACE])
        .property("protected mixed $context")
        .method("initialize(mixed $context): void", |this, args| {
            this.set("context", args[0].clone())?;
            Ok(Value::Null)
        })
        .method(
            "validateInContext(mixed $value, mixed $constraint, mixed $context): void",
            validate_in_context,
        )
        .method("protected formatTypeOf(mixed $value): string", |_, args| {
            Ok(args[0].debug_type().as_str().into())
        })
        .method(
            "protected formatValue(mixed $value, int $format = 0): string",
            |_, args| Ok(format_value(&args[0], flags(&args[1])).into()),
        )
        .method(
            "protected formatValues(array $values, int $format = 0): string",
            |_, args| {
                let values = php::values(&args[0])?;
                Ok(format_values(&values, flags(&args[1])).into())
            },
        )
        .register();
}

/// `validateInContext()`.
fn validate_in_context(this: &Value, args: &[Value]) -> Outcome {
    let old = this.get("context").unwrap_or_default();
    this.set("context", args[2].clone())?;
    let result = this.call("validate", &[&args[0], &args[1]]);
    this.set("context", old)?;
    result.map(|_| Value::Null)
}

/// The `$format` argument.
fn flags(format: &Value) -> Format {
    Format(u8::try_from(format.int()).unwrap_or_default())
}
