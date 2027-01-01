//! `IntegerDistributor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Distributor/IntegerDistributor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Distributor\IntegerDistributor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Distributor\IntegerDistributorInterface"])
        .method(
            "distribute(float $amount, int $numberOfTargets): array",
            distribute,
        )
        .register();
}

/// `distribute()`.
fn distribute(_: &Value, args: &[Value]) -> Outcome {
    let mut amount = args[0].clone();
    let number_of_targets = &args[1];
    let mut i;
    assert::is_true(&[
        &Value::from(!ops::less(number_of_targets, &Value::from(1))),
        &Value::from("Number of targets must be bigger than 0."),
    ])?;
    let sign = if ops::less(&amount, &Value::from(0)) {
        Value::from(-1)
    } else {
        Value::from(1)
    };
    amount = php::abs(&[&amount])?;
    let low = php::intval(&ops::div(&amount, number_of_targets)?);
    let high = ops::add(&low, &Value::from(1))?;
    let remainder = ops::modulo(&amount, number_of_targets)?;
    let mut result = Value::from(PhpArray::new());
    {
        i = Value::from(0);
        while ops::less(&i, &remainder) {
            php::assign(&mut result, &[None], ops::mul(&high, &sign)?)?;
            i = ops::add(&i, &Value::from(1))?;
        }
    }
    {
        i = remainder.clone();
        while ops::less(&i, number_of_targets) {
            php::assign(&mut result, &[None], ops::mul(&low, &sign)?)?;
            i = ops::add(&i, &Value::from(1))?;
        }
    }
    Ok(result)
}
