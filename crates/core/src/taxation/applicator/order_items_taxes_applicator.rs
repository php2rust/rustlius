//! `OrderItemsTaxesApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Taxation/Applicator/OrderItemsTaxesApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Taxation\Applicator\OrderItemsTaxesApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Taxation\Applicator\OrderTaxesApplicatorInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Core\Distributor\IntegerDistributorInterface",
            r"Sylius\Component\Core\Distributor\ProportionalIntegerDistributorInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\OrderItemInterface",
            r"Sylius\Component\Core\Model\OrderItemUnitInterface",
            r"Sylius\Component\Core\Model\TaxRateInterface",
            r"Sylius\Component\Order\Factory\AdjustmentFactoryInterface",
            r"Sylius\Component\Taxation\Calculator\CalculatorInterface",
            r"Sylius\Component\Taxation\Resolver\TaxRateResolverInterface",
        ])
        .property("private CalculatorInterface $calculator")
        .property("private AdjustmentFactoryInterface $adjustmentFactory")
        .property("private IntegerDistributorInterface $distributor")
        .property("private TaxRateResolverInterface $taxRateResolver")
        .property("private ProportionalIntegerDistributorInterface $proportionalIntegerDistributor")
        .method(
            "__construct(\
                 CalculatorInterface $calculator, AdjustmentFactoryInterface \
                 $adjustmentFactory, IntegerDistributorInterface $distributor, \
                 TaxRateResolverInterface $taxRateResolver, \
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
        .method(
            "private distributeTaxesToUnits(\
                 float $totalTaxAmount, int $quantity, OrderItemInterface $item, \
                 TaxRateInterface $taxRate): void",
            distribute_taxes_to_units,
        )
        .method(
            "private checkItemsQuantities(OrderInterface $order): void",
            check_items_quantities,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("calculator", args[0].clone())?;
    this.set("adjustmentFactory", args[1].clone())?;
    this.set("distributor", args[2].clone())?;
    this.set("taxRateResolver", args[3].clone())?;
    this.set("proportionalIntegerDistributor", args[4].clone())?;
    Ok(Value::Null)
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let zone = &args[1];
    this.call("checkItemsQuantities", &[order])?;
    let items = order.call("getItems", &[])?.call("getValues", &[])?;
    let mut item_tax_float_amounts = Value::from(PhpArray::new());
    let mut item_tax_rates = Value::from(PhpArray::new());
    for (index, item) in items.pairs()? {
        let tax_rate = this.get("taxRateResolver")?.call(
            "resolve",
            &[
                &item.call("getVariant", &[])?,
                &Value::from(php_array!["zone" => zone.clone()]),
            ],
        )?;
        if tax_rate.is_null() {
            php::assign(
                &mut item_tax_float_amounts,
                &[Some(index.clone())],
                Value::from(0),
            )?;
            continue;
        }
        php::assign(
            &mut item_tax_float_amounts,
            &[Some(index.clone())],
            this.get("calculator")?
                .call("calculate", &[&item.call("getTotal", &[])?, &tax_rate])?,
        )?;
        php::assign(
            &mut item_tax_rates,
            &[Some(index.clone())],
            tax_rate.clone(),
        )?;
    }
    let item_tax_whole_amounts = php::array_map(&[
        &php::closure(move |args| {
            let amount = &args[0];
            Ok(php::intval(&php::round(&[amount])?))
        }),
        &item_tax_float_amounts,
    ])?;
    let item_total_tax_whole_amount = php::intval(&php::round(&[&php::array_sum(&[
        &item_tax_float_amounts,
    ])?])?);
    let item_split_taxes = this.get("proportionalIntegerDistributor")?.call(
        "distribute",
        &[&item_tax_whole_amounts, &item_total_tax_whole_amount],
    )?;
    for (index, item) in items.pairs()? {
        if same(&Value::from(0), &item_split_taxes.item(&index)?)
            || !item_tax_rates.has_item(&index)?
        {
            continue;
        }
        this.call(
            "distributeTaxesToUnits",
            &[
                &item_split_taxes.item(&index)?,
                &item.call("getQuantity", &[])?,
                &item,
                &item_tax_rates.item(&index)?,
            ],
        )?;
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

/// `distributeTaxesToUnits()`.
fn distribute_taxes_to_units(this: &Value, args: &[Value]) -> Outcome {
    let total_tax_amount = &args[0];
    let quantity = &args[1];
    let item = &args[2];
    let tax_rate = &args[3];
    let unit_split_taxes = this
        .get("distributor")?
        .call("distribute", &[total_tax_amount, quantity])?;
    let units = item.call("getUnits", &[])?.call("getValues", &[])?;
    for (mut index, unit) in units.pairs()? {
        if !php::array_key_exists(&[&index, &unit_split_taxes])?.is_truthy() {
            index = ops::sub(&php::count(&[&unit_split_taxes])?, &Value::from(1))?;
        }
        if same(&Value::from(0), &unit_split_taxes.item(&index)?) {
            continue;
        }
        this.call(
            "addAdjustment",
            &[&unit, &unit_split_taxes.item(&index)?, tax_rate],
        )?;
    }
    Ok(Value::Null)
}

/// `checkItemsQuantities()`.
fn check_items_quantities(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    for (_, item) in order.call("getItems", &[])?.pairs()? {
        assert::not_same(&[
            &item.call("getQuantity", &[])?,
            &Value::from(0),
            &Value::from("Cannot apply tax to order item with 0 quantity."),
        ])?;
    }
    Ok(Value::Null)
}
