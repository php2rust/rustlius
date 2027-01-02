//! `CreditCardDate`.
//!
//! Upstream: payum/payum-bundle/Validator/Constraints/CreditCardDate.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Validator\Constraints\CreditCardDate";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\Constraint")
        .property("$minMessage = 'validator.credit_card.invalidDate'")
        .property("$invalidMessage = 'validator.credit_card.invalidDate'")
        .property("$min")
        .method(
            "__construct(\
                 string|array|null $min = null, ?string $minMessage = null, ?string \
                 $invalidMessage = null, ?array $groups = null, mixed $payload = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let min = &args[0];
    let mut min_message = args[1].clone();
    let mut invalid_message = args[2].clone();
    let groups = &args[3];
    let payload = &args[4];
    let mut min_value = Value::Null;
    if php::is_array(&[min])?.is_truthy() {
        let options = min.clone();
        min_value = match options.item(&Value::from("min"))? {
            Value::Null => Value::Null,
            value => value,
        };
        min_message = match options.item(&Value::from("minMessage"))? {
            Value::Null => min_message.clone(),
            value => value,
        };
        invalid_message = match options.item(&Value::from("invalidMessage"))? {
            Value::Null => invalid_message.clone(),
            value => value,
        };
        this.call_of(
            r"Symfony\Component\Validator\Constraint",
            "__construct",
            &[&options, groups, payload],
        )?;
    } else {
        min_value = min.clone();
        this.call_of(
            r"Symfony\Component\Validator\Constraint",
            "__construct",
            &[&Value::from(PhpArray::new()), groups, payload],
        )?;
    }
    if !min_value.is_null() {
        this.set("min", min_value.clone())?;
    }
    if !min_message.is_null() {
        this.set("minMessage", min_message.clone())?;
    }
    if !invalid_message.is_null() {
        this.set("invalidMessage", invalid_message.clone())?;
    }
    if this.get("min")?.is_null() {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\MissingOptionsException",
            &[
                &php::concat(&[
                    &Value::from("Either option \"min\" must be given for constraint "),
                    &Value::from(r"Payum\Bundle\PayumBundle\Validator\Constraints\CreditCardDate"),
                ])?,
                &Value::from(php_array!["min"]),
            ],
        )?);
    }
    this.set("min", construct("DateTime", &[&this.get("min")?])?)?;
    this.get("min")?
        .call("modify", &[&Value::from("last day of this month")])?;
    Ok(Value::Null)
}
