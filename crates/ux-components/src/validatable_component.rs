//! `ValidatableComponentTrait`.
//!
//! Upstream: symfony/ux-live-component/src/ValidatableComponentTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn validatable_component(class: Class) -> Class {
    class
.property(r"private ?\Symfony\UX\LiveComponent\ComponentValidatorInterface $componentValidator = null")
.property(r"private ?\Symfony\UX\LiveComponent\Component\ComponentValidationErrors $validationErrors = null")
.property("bool $isValidated = false")
.property("array $validatedFields = []")
.method("validate(bool $throw = true): void", validate)
.method("validateField(string $propertyName, bool $throw = true): void", validate_field)
.method(r"getError(string $propertyPath): ?\Symfony\Component\Validator\ConstraintViolation", get_error)
.method(r"getErrorsObject(): \Symfony\UX\LiveComponent\Component\ComponentValidationErrors", get_errors_object)
.method("getErrors(string $propertyPath): array", get_errors)
.method("isValid(): bool", is_valid)
.method("clearValidation(): void", clear_validation)
.method("validateAfterHydration(): void", validate_after_hydration)
.setter("setComponentValidator(\
                 \\Symfony\\UX\\LiveComponent\\ComponentValidatorInterface \
                 $componentValidator): void", "componentValidator")
.method("private resetValidation(): void", reset_validation)
.method(r"private getValidator(): \Symfony\UX\LiveComponent\ComponentValidatorInterface", get_validator)
.method("private getValidationErrors(): \
                 \\Symfony\\UX\\LiveComponent\\Component\\ComponentValidationErrors", get_validation_errors)
.attribute("$isValidated", "LiveProp", &[("writable", true.into())])
.attribute("$validatedFields", "LiveProp", &[("writable", true.into())])
.attribute("getErrorsObject", "ExposeInTemplate", &[("0", "_errors".into())])
.attribute("validateAfterHydration", "PostHydrate", &[])
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let throw = &args[0];
    this.set("validatedFields", Value::from(PhpArray::new()))?;
    this.set("isValidated", Value::from(true))?;
    this.call("getValidationErrors", &[])?.call(
        "setAll",
        &[&this.call("getValidator", &[])?.call("validate", &[this])?],
    )?;
    if throw.is_truthy()
        && ops::less(
            &Value::from(0),
            &php::count(&[&this.call("getValidationErrors", &[])?])?,
        )
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException",
            &[&Value::from("Component validation failed.")],
        )?);
    }
    Ok(Value::Null)
}

/// `validateField()`.
fn validate_field(this: &Value, args: &[Value]) -> Outcome {
    let property_name = &args[0];
    let throw = &args[1];
    if !php::in_array(&[
        property_name,
        &this.get("validatedFields")?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        this.assign_item("validatedFields", &[None], property_name.clone())?;
    }
    let errors = this
        .call("getValidator", &[])?
        .call("validateField", &[this, property_name])?;
    this.call("getValidationErrors", &[])?
        .call("set", &[property_name, &errors])?;
    if throw.is_truthy() && ops::less(&Value::from(0), &php::count(&[&errors])?) {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException",
            &[&php::sprintf(&[
                &Value::from("The \"%s\" field of the component failed validation."),
                property_name,
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `getError()`.
fn get_error(this: &Value, args: &[Value]) -> Outcome {
    let property_path = &args[0];
    let violations = this
        .call("getValidationErrors", &[])?
        .call("getViolations", &[property_path])?;
    violations.item(&Value::from(0))
}

/// `getErrorsObject()`.
fn get_errors_object(this: &Value, _: &[Value]) -> Outcome {
    this.call("getValidationErrors", &[])
}

/// `getErrors()`.
fn get_errors(this: &Value, args: &[Value]) -> Outcome {
    let property_path = &args[0];
    this.call("getValidationErrors", &[])?
        .call("getAll", &[property_path])
}

/// `isValid()`.
fn is_valid(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &Value::from(0),
        &php::count(&[&this.call("getValidationErrors", &[])?])?,
    )))
}

/// `clearValidation()`.
fn clear_validation(this: &Value, _: &[Value]) -> Outcome {
    this.set("isValidated", Value::from(false))?;
    this.set("validatedFields", Value::from(PhpArray::new()))?;
    this.call("getValidationErrors", &[])?.call("clear", &[])?;
    Ok(Value::Null)
}

/// `validateAfterHydration()`.
fn validate_after_hydration(this: &Value, _: &[Value]) -> Outcome {
    if this.get("isValidated")?.is_truthy() {
        this.call("validate", &[&Value::from(false)])?;
        return Ok(Value::Null);
    }
    if ops::less(
        &Value::from(1000),
        &php::count(&[&this.get("validatedFields")?])?,
    ) {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
            &[&Value::from("Too many validated fields.")],
        )?);
    }
    for (_, validated_field) in this.get("validatedFields")?.pairs()? {
        if !php::is_string(&[&validated_field])?.is_truthy() {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
                &[&Value::from("The validated fields must be strings.")],
            )?);
        }
        this.call("validateField", &[&validated_field, &Value::from(false)])?;
    }
    Ok(Value::Null)
}

/// `resetValidation()`.
fn reset_validation(this: &Value, _: &[Value]) -> Outcome {
    this.set("isValidated", Value::from(false))?;
    this.set("validatedFields", Value::from(PhpArray::new()))?;
    this.set("validationErrors", Value::Null)?;
    Ok(Value::Null)
}

/// `getValidator()`.
fn get_validator(this: &Value, _: &[Value]) -> Outcome {
    if !this.get("componentValidator")?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "The ComponentValidator service was not injected into \"%s\". Did you forget \
                 to autowire this service or configure the setComponentValidator() call?",
                ),
                &php::class_of(this),
            ])?],
        )?);
    }
    this.get("componentValidator")
}

/// `getValidationErrors()`.
fn get_validation_errors(this: &Value, _: &[Value]) -> Outcome {
    if this.get("validationErrors")?.is_null() {
        this.set(
            "validationErrors",
            construct(
                r"Symfony\UX\LiveComponent\Component\ComponentValidationErrors",
                &[],
            )?,
        )?;
    }
    this.get("validationErrors")
}
