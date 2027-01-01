//! `ProportionalIntegerDistributor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Distributor/ProportionalIntegerDistributor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Distributor\ProportionalIntegerDistributor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Distributor\ProportionalIntegerDistributorInterface"])
        .method(
            "distribute(array $integers, int $amount): array",
            distribute,
        )
        .method(
            "private distributeAmounts(array $integers, int $amount, int $total): array",
            distribute_amounts,
        )
        .method(
            "private distributeRemainder(array $distributedAmounts, int $remainder): array",
            distribute_remainder,
        )
        .register();
}

/// `distribute()`.
fn distribute(this: &Value, args: &[Value]) -> Outcome {
    let integers = &args[0];
    let amount = &args[1];
    assert::all_integer(&[integers])?;
    let total = php::array_sum(&[integers])?;
    let distributed = this.call("distributeAmounts", &[integers, amount, &total])?;
    let remainder = ops::sub(amount, &php::array_sum(&[&distributed])?)?;
    if same(&Value::from(0), &remainder) || same(amount, &remainder) {
        return Ok(distributed);
    }
    this.call("distributeRemainder", &[&distributed, &remainder])
}

/// `distributeAmounts()`.
fn distribute_amounts(_: &Value, args: &[Value]) -> Outcome {
    let integers = &args[0];
    let amount = &args[1];
    let total = &args[2];
    php::array_map(&[
        &{
            let amount = amount.clone();
            let total = total.clone();
            php::closure(move |args| {
                let item = &args[0];
                Ok(if same(&Value::from(0), item) {
                    Value::from(0)
                } else {
                    php::intval(&php::round(&[
                        &ops::div(&ops::mul(item, &amount)?, &total)?,
                        &Value::from(0),
                        &Value::from(2),
                    ])?)
                })
            })
        },
        integers,
    ])
}

/// `distributeRemainder()`.
fn distribute_remainder(_: &Value, args: &[Value]) -> Outcome {
    let mut distributed_amounts = args[0].clone();
    let remainder = &args[1];
    let i_max = php::abs(&[remainder])?;
    let mut i = Value::from(0);
    for (key, _) in distributed_amounts.pairs()? {
        if same(&i, &i_max) {
            break;
        }
        {
            let value = ops::add(
                &distributed_amounts.item(&key)?,
                &if !ops::less(remainder, &Value::from(0)) {
                    Value::from(1)
                } else {
                    Value::from(-1)
                },
            )?;
            php::assign(&mut distributed_amounts, &[Some(key.clone())], value)?;
        }
        i = ops::add(&i, &Value::from(1))?;
    }
    Ok(distributed_amounts)
}
