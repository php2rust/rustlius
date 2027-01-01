//! `OrderShipmentProcessor`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/OrderProcessing/OrderShipmentProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\OrderProcessing\OrderShipmentProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Order\Processor\OrderProcessorInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ShipmentInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Shipping\Resolver\DefaultShippingMethodResolverInterface",
            r"Sylius\Component\Shipping\Resolver\ShippingMethodsResolverInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private DefaultShippingMethodResolverInterface $defaultShippingMethodResolver")
        .property("private FactoryInterface $shipmentFactory")
        .property("private ShippingMethodsResolverInterface $shippingMethodsResolver")
        .method(
            "__construct(\
                 DefaultShippingMethodResolverInterface $defaultShippingMethodResolver, \
                 FactoryInterface $shipmentFactory, ShippingMethodsResolverInterface \
                 $shippingMethodsResolver)",
            constructor,
        )
        .method("process(OrderInterface $order): void", process)
        .method(
            "private createNewOrderShipment(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order): void",
            create_new_order_shipment,
        )
        .method(
            "private processShipmentUnits(\
                 OrderInterface $order, ShipmentInterface $shipment): void",
            process_shipment_units,
        )
        .method(
            "private recalculateExistingShipmentWithProperMethod(\
                 \\Sylius\\Component\\Core\\Model\\OrderInterface $order): void",
            recalculate_existing_shipment_with_proper_method,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultShippingMethodResolver", args[0].clone())?;
    this.set("shipmentFactory", args[1].clone())?;
    this.set("shippingMethodsResolver", args[2].clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    assert::is_instance_of(&[
        order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    if !order.call("canBeProcessed", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    if order.call("isEmpty", &[])?.is_truthy()
        || !order.call("isShippingRequired", &[])?.is_truthy()
    {
        order.call("removeShipments", &[])?;
        return Ok(Value::Null);
    }
    if order.call("hasShipments", &[])?.is_truthy() {
        this.call("recalculateExistingShipmentWithProperMethod", &[order])?;
        return Ok(Value::Null);
    }
    this.call("createNewOrderShipment", &[order])?;
    Ok(Value::Null)
}

/// `createNewOrderShipment()`.
fn create_new_order_shipment(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let shipment = this.get("shipmentFactory")?.call("createNew", &[])?;
    shipment.call("setOrder", &[order])?;
    match php::attempt(|| {
        this.call("processShipmentUnits", &[order, &shipment])?;
        shipment.call(
            "setMethod",
            &[&this
                .get("defaultShippingMethodResolver")?
                .call("getDefaultShippingMethod", &[&shipment])?],
        )?;
        order.call("addShipment", &[&shipment])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Shipping\Exception\UnresolvedDefaultShippingMethodException"],
            ) =>
        {
            for (_, unit) in shipment.call("getUnits", &[])?.pairs()? {
                shipment.call("removeUnit", &[&unit])?;
            }
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `processShipmentUnits()`.
fn process_shipment_units(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let shipment = &args[1];
    for (_, unit) in shipment.call("getUnits", &[])?.pairs()? {
        shipment.call("removeUnit", &[&unit])?;
    }
    assert::is_instance_of(&[
        order,
        &Value::from(r"Sylius\Component\Core\Model\OrderInterface"),
    ])?;
    for (_, item_unit) in order.call("getItemUnits", &[])?.pairs()? {
        let shippable = item_unit.call("getShippable", &[])?;
        if item_unit.call("getShipment", &[])?.is_null()
            && shippable.call("isShippingRequired", &[])?.is_truthy()
        {
            shipment.call("addUnit", &[&item_unit])?;
        }
    }
    Ok(Value::Null)
}

/// `recalculateExistingShipmentWithProperMethod()`.
fn recalculate_existing_shipment_with_proper_method(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let shipment = order.call("getShipments", &[])?.call("first", &[])?;
    this.call("processShipmentUnits", &[order, &shipment])?;
    if !php::in_array(&[
        &shipment.call("getMethod", &[])?,
        &this
            .get("shippingMethodsResolver")?
            .call("getSupportedMethods", &[&shipment])?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        match php::attempt(|| {
            shipment.call(
                "setMethod",
                &[&this
                    .get("defaultShippingMethodResolver")?
                    .call("getDefaultShippingMethod", &[&shipment])?],
            )?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[
                        r"Sylius\Component\Shipping\Exception\UnresolvedDefaultShippingMethodException",
                    ],
                ) =>
            {
                return Ok(Value::Null);
            }
            Err(thrown) => return Err(thrown),
        }
    }
    Ok(Value::Null)
}
