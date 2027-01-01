//! `OrderItemUnitsTaxesApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Taxation/Applicator/OrderItemUnitsTaxesApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Taxation\Applicator\OrderItemUnitsTaxesApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Taxation\Applicator\OrderTaxesApplicatorInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Core\Distributor\ProportionalIntegerDistributorInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\OrderItemUnitInterface",
            r"Sylius\Component\Core\Model\TaxRateInterface",
            r"Sylius\Component\Order\Factory\AdjustmentFactoryInterface",
            r"Sylius\Component\Taxation\Calculator\CalculatorInterface",
            r"Sylius\Component\Taxation\Resolver\TaxRateResolverInterface",
        ])
        .property("private CalculatorInterface $calculator")
        .property("private AdjustmentFactoryInterface $adjustmentFactory")
        .property("private TaxRateResolverInterface $taxRateResolver")
        .property("private ProportionalIntegerDistributorInterface $proportionalIntegerDistributor")
        .method(
            "__construct(\
                 CalculatorInterface $calculator, AdjustmentFactoryInterface \
                 $adjustmentFactory, TaxRateResolverInterface $taxRateResolver, \
                 ProportionalIntegerDistributorInterface $proportionalIntegerDistributor)",
            constructor,
        )
        .method(
            "apply(OrderInterface $order, ZoneInterface $zone): void",
            apply,
        )
        .method(
            "private addAdjustment(\
                 OrderItemUnitInterface $unit, int $taxAmount, TaxRateInterface $taxRate): \
                 void",
            add_adjustment,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("calculator", args[0].clone())?;
    this.set("adjustmentFactory", args[1].clone())?;
    this.set("taxRateResolver", args[2].clone())?;
    this.set("proportionalIntegerDistributor", args[3].clone())?;
    Ok(Value::Null)
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let zone = &args[1];
    for (_, item) in order.call("getItems", &[])?.pairs()? {
        let tax_rate = this.get("taxRateResolver")?.call(
            "resolve",
            &[
                &item.call("getVariant", &[])?,
                &Value::from(php_array!["zone" => zone.clone()]),
            ],
        )?;
        if tax_rate.is_null() {
            continue;
        }
        let units = item.call("getUnits", &[])?.call("getValues", &[])?;
        let mut unit_tax_float_amounts = Value::from(PhpArray::new());
        let mut unit_tax_rates = Value::from(PhpArray::new());
        for (index, unit) in units.pairs()? {
            php::assign(
                &mut unit_tax_float_amounts,
                &[Some(index.clone())],
                this.get("calculator")?
                    .call("calculate", &[&unit.call("getTotal", &[])?, &tax_rate])?,
            )?;
            php::assign(
                &mut unit_tax_rates,
                &[Some(index.clone())],
                tax_rate.clone(),
            )?;
        }
        let unit_tax_whole_amounts = php::array_map(&[
            &php::closure(move |args| {
                let amount = &args[0];
                Ok(php::intval(&php::round(&[amount])?))
            }),
            &unit_tax_float_amounts,
        ])?;
        let unit_total_tax_whole_amount = php::intval(&php::round(&[&php::array_sum(&[
            &unit_tax_float_amounts,
        ])?])?);
        let unit_split_taxes = this.get("proportionalIntegerDistributor")?.call(
            "distribute",
            &[&unit_tax_whole_amounts, &unit_total_tax_whole_amount],
        )?;
        for (index, unit) in units.pairs()? {
            if same(&Value::from(0), &unit_split_taxes.item(&index)?)
                || !unit_tax_rates.has_item(&index)?
            {
                continue;
            }
            this.call(
                "addAdjustment",
                &[
                    &unit,
                    &unit_split_taxes.item(&index)?,
                    &unit_tax_rates.item(&index)?,
                ],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `addAdjustment()`.
fn add_adjustment(this: &Value, args: &[Value]) -> Outcome {
    let unit = &args[0];
    let tax_amount = &args[1];
    let tax_rate = &args[2];
    let unit_tax_adjustment = this.get("adjustmentFactory")?.call("createWithData", &[&Value::from("tax"), &tax_rate.call("getLabel", &[])?, tax_amount, &tax_rate.call("isIncludedInPrice", &[])?, &Value::from(php_array!["taxRateCode" => tax_rate.call("getCode", &[])?, "taxRateName" => tax_rate.call("getName", &[])?, "taxRateAmount" => tax_rate.call("getAmount", &[])?])])?;
    unit.call("addAdjustment", &[&unit_tax_adjustment])?;
    Ok(Value::Null)
}
