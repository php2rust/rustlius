//! `Order`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Order.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Order";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one list, as in the PHP class")]
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Order\Model\Order")
        .implements(&[
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Promotion\Model\PromotionSubjectInterface",
            r"Sylius\Component\Channel\Model\ChannelAwareInterface",
            r"Sylius\Component\Customer\Model\CustomerAwareInterface",
            r"Sylius\Component\Promotion\Model\PromotionCouponAwarePromotionSubjectInterface",
            r"Sylius\Component\Promotion\Model\CountablePromotionSubjectInterface",
            r"Sylius\Component\Payment\Model\PaymentsSubjectInterface",
        ])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\User\Model\UserInterface",
        ])
        .property("protected $customer")
        .property("protected $channel")
        .property("protected $shippingAddress")
        .property("protected $billingAddress")
        .property("protected $payments")
        .property("protected $shipments")
        .property("protected $currencyCode")
        .property("protected $localeCode")
        .property("protected $promotionCoupon")
        .property("protected $checkoutState = 'cart'")
        .property("protected $paymentState = 'cart'")
        .property("protected $shippingState = 'cart'")
        .property("protected $promotions")
        .property("protected $tokenValue")
        .property("protected $customerIp")
        .property("protected bool $createdByGuest = true")
        .method("__construct()", constructor)
        .getter(
            r"getCustomer(): ?\Sylius\Component\Customer\Model\CustomerInterface",
            "customer",
        )
        .method(
            r"setCustomer(?\Sylius\Component\Customer\Model\CustomerInterface $customer): void",
            set_customer,
        )
        .method(
            "setCustomerWithAuthorization(\
                 ?\\Sylius\\Component\\Customer\\Model\\CustomerInterface $customer): void",
            set_customer_with_authorization,
        )
        .getter(
            r"getChannel(): ?\Sylius\Component\Channel\Model\ChannelInterface",
            "channel",
        )
        .method(
            r"setChannel(?\Sylius\Component\Channel\Model\ChannelInterface $channel): void",
            set_channel,
        )
        .method("getUser(): ?UserInterface", get_user)
        .getter("getShippingAddress(): ?AddressInterface", "shippingAddress")
        .setter(
            "setShippingAddress(?AddressInterface $address): void",
            "shippingAddress",
        )
        .getter("getBillingAddress(): ?AddressInterface", "billingAddress")
        .setter(
            "setBillingAddress(?AddressInterface $address): void",
            "billingAddress",
        )
        .getter("getCheckoutState(): ?string", "checkoutState")
        .setter(
            "setCheckoutState(?string $checkoutState): void",
            "checkoutState",
        )
        .getter("getPaymentState(): ?string", "paymentState")
        .setter(
            "setPaymentState(?string $paymentState): void",
            "paymentState",
        )
        .method("getItemUnits(): Collection", get_item_units)
        .method(
            "getItemUnitsByVariant(ProductVariantInterface $variant): Collection",
            get_item_units_by_variant,
        )
        .method("getPayments(): Collection", get_payments)
        .not_empty("hasPayments(): bool", "payments")
        .method(
            r"addPayment(\Sylius\Component\Payment\Model\PaymentInterface $payment): void",
            add_payment,
        )
        .method(
            r"removePayment(\Sylius\Component\Payment\Model\PaymentInterface $payment): void",
            remove_payment,
        )
        .contains(
            r"hasPayment(\Sylius\Component\Payment\Model\PaymentInterface $payment): bool",
            "payments",
        )
        .method(
            "getLastPayment(?string $state = null): ?PaymentInterface",
            get_last_payment,
        )
        .method("isShippingRequired(): bool", is_shipping_required)
        .getter("getShipments(): Collection", "shipments")
        .not_empty("hasShipments(): bool", "shipments")
        .method(
            "addShipment(ShipmentInterface $shipment): void",
            add_shipment,
        )
        .method(
            "removeShipment(ShipmentInterface $shipment): void",
            remove_shipment,
        )
        .method("removeShipments(): void", remove_shipments)
        .contains(
            "hasShipment(ShipmentInterface $shipment): bool",
            "shipments",
        )
        .getter(
            r"getPromotionCoupon(): ?\Sylius\Component\Promotion\Model\PromotionCouponInterface",
            "promotionCoupon",
        )
        .setter(
            "setPromotionCoupon(\
                 ?\\Sylius\\Component\\Promotion\\Model\\PromotionCouponInterface $coupon): \
                 void",
            "promotionCoupon",
        )
        .method(
            "getPromotionSubjectTotal(): int",
            get_promotion_subject_total,
        )
        .method(
            "getPromotionSubjectCount(): int",
            get_promotion_subject_count,
        )
        .method("getItemsSubtotal(): int", get_items_subtotal)
        .getter("getCurrencyCode(): ?string", "currencyCode")
        .setter(
            "setCurrencyCode(?string $currencyCode): void",
            "currencyCode",
        )
        .getter("getLocaleCode(): ?string", "localeCode")
        .method("setLocaleCode(?string $localeCode): void", set_locale_code)
        .getter("getShippingState(): ?string", "shippingState")
        .setter("setShippingState(?string $state): void", "shippingState")
        .contains(
            r"hasPromotion(\Sylius\Component\Promotion\Model\PromotionInterface $promotion): bool",
            "promotions",
        )
        .method(
            r"addPromotion(\Sylius\Component\Promotion\Model\PromotionInterface $promotion): void",
            add_promotion,
        )
        .method(
            "removePromotion(\
                 \\Sylius\\Component\\Promotion\\Model\\PromotionInterface $promotion): void",
            remove_promotion,
        )
        .getter("getPromotions(): Collection", "promotions")
        .method("getTaxTotal(): int", get_tax_total)
        .method("getShippingTaxTotal(): int", get_shipping_tax_total)
        .method("getTaxExcludedTotal(): int", get_tax_excluded_total)
        .method("getTaxIncludedTotal(): int", get_tax_included_total)
        .method("getShippingTotal(): int", get_shipping_total)
        .method("getOrderPromotionTotal(): int", get_order_promotion_total)
        .method(
            "getOrderAndItemPromotionTotal(): int",
            get_order_and_item_promotion_total,
        )
        .method(
            "getShippingPromotionTotal(): int",
            get_shipping_promotion_total,
        )
        .getter("getTokenValue(): ?string", "tokenValue")
        .setter("setTokenValue(?string $tokenValue): void", "tokenValue")
        .getter("getCustomerIp(): ?string", "customerIp")
        .setter("setCustomerIp(?string $customerIp): void", "customerIp")
        .method(
            "getNonDiscountedItemsTotal(): int",
            get_non_discounted_items_total,
        )
        .getter("isCreatedByGuest(): bool", "createdByGuest")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(r"Sylius\Component\Order\Model\Order", "__construct", &[])?;
    this.set("payments", collection::empty())?;
    this.set("shipments", collection::empty())?;
    this.set("promotions", collection::empty())?;
    Ok(Value::Null)
}

/// `setCustomer()`.
fn set_customer(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    assert::null_or_is_instance_of(&[
        customer,
        &Value::from(r"Sylius\Component\Core\Model\CustomerInterface"),
    ])?;
    this.set("customer", customer.clone())?;
    Ok(Value::Null)
}

/// `setCustomerWithAuthorization()`.
fn set_customer_with_authorization(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    this.call("setCustomer", &[customer])?;
    this.set("createdByGuest", Value::from(false))?;
    Ok(Value::Null)
}

/// `setChannel()`.
fn set_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    assert::is_instance_of(&[
        channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    this.set("channel", channel.clone())?;
    Ok(Value::Null)
}

/// `getUser()`.
fn get_user(this: &Value, _: &[Value]) -> Outcome {
    if this.get("customer")?.is_null() {
        return Ok(Value::Null);
    }
    this.get("customer")?.call("getUser", &[])
}

/// `getItemUnits()`.
fn get_item_units(this: &Value, _: &[Value]) -> Outcome {
    let units = collection::empty();
    for (_, item) in this.call("getItems", &[])?.pairs()? {
        for (_, unit) in item.call("getUnits", &[])?.pairs()? {
            assert::is_instance_of(&[
                &unit,
                &Value::from(r"Sylius\Component\Core\Model\OrderItemUnitInterface"),
            ])?;
            units.call("add", &[&unit])?;
        }
    }
    Ok(units)
}

/// `getItemUnitsByVariant()`.
fn get_item_units_by_variant(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    this.call("getItemUnits", &[])?.call(
        "filter",
        &[&{
            let variant = variant.clone();
            php::closure(move |args| {
                let item_unit = &args[0];
                Ok(Value::from(same(
                    &variant,
                    &item_unit.call("getStockable", &[])?,
                )))
            })
        }],
    )
}

/// `getPayments()`.
fn get_payments(this: &Value, _: &[Value]) -> Outcome {
    this.get("payments")
}

/// `addPayment()`.
fn add_payment(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    assert::is_instance_of(&[
        payment,
        &Value::from(r"Sylius\Component\Core\Model\PaymentInterface"),
    ])?;
    if !this.call("hasPayment", &[payment])?.is_truthy() {
        this.get("payments")?.call("add", &[payment])?;
        payment.call("setOrder", &[this])?;
    }
    Ok(Value::Null)
}

/// `removePayment()`.
fn remove_payment(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    assert::is_instance_of(&[
        payment,
        &Value::from(r"Sylius\Component\Core\Model\PaymentInterface"),
    ])?;
    if this.call("hasPayment", &[payment])?.is_truthy() {
        this.get("payments")?.call("removeElement", &[payment])?;
        payment.call("setOrder", &[&Value::Null])?;
    }
    Ok(Value::Null)
}

/// `getLastPayment()`.
fn get_last_payment(this: &Value, args: &[Value]) -> Outcome {
    let state = &args[0];
    if this.get("payments")?.call("isEmpty", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let payment = this
        .get("payments")?
        .call(
            "filter",
            &[&{
                let state = state.clone();
                php::closure(move |args| {
                    let payment = &args[0];
                    Ok(Value::from(
                        state.is_null() || same(&payment.call("getState", &[])?, &state),
                    ))
                })
            }],
        )?
        .call("last", &[])?;
    Ok(if same(&payment, &Value::from(false)) {
        Value::Null
    } else {
        payment
    })
}

/// `isShippingRequired()`.
fn is_shipping_required(this: &Value, _: &[Value]) -> Outcome {
    for (_, order_item) in this.get("items")?.pairs()? {
        assert::is_instance_of(&[
            &order_item,
            &Value::from(r"Sylius\Component\Core\Model\OrderItemInterface"),
        ])?;
        if order_item
            .call("getVariant", &[])?
            .call("isShippingRequired", &[])?
            .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `addShipment()`.
fn add_shipment(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    if !this.call("hasShipment", &[shipment])?.is_truthy() {
        shipment.call("setOrder", &[this])?;
        this.get("shipments")?.call("add", &[shipment])?;
    }
    Ok(Value::Null)
}

/// `removeShipment()`.
fn remove_shipment(this: &Value, args: &[Value]) -> Outcome {
    let shipment = &args[0];
    if this.call("hasShipment", &[shipment])?.is_truthy() {
        shipment.call("setOrder", &[&Value::Null])?;
        this.get("shipments")?.call("removeElement", &[shipment])?;
    }
    Ok(Value::Null)
}

/// `removeShipments()`.
fn remove_shipments(this: &Value, _: &[Value]) -> Outcome {
    for (_, shipment) in this.get("shipments")?.pairs()? {
        for (_, unit) in shipment.call("getUnits", &[])?.pairs()? {
            shipment.call("removeUnit", &[&unit])?;
        }
    }
    this.get("shipments")?.call("clear", &[])?;
    Ok(Value::Null)
}

/// `getPromotionSubjectTotal()`.
fn get_promotion_subject_total(this: &Value, _: &[Value]) -> Outcome {
    this.call("getItemsTotal", &[])
}

/// `getPromotionSubjectCount()`.
fn get_promotion_subject_count(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTotalQuantity", &[])
}

/// `getItemsSubtotal()`.
fn get_items_subtotal(this: &Value, _: &[Value]) -> Outcome {
    let items = this.call("getItems", &[])?.call("toArray", &[])?;
    php::array_reduce(&[
        &items,
        &php::closure(move |args| {
            let subtotal = &args[0];
            let item = &args[1];
            ops::add(subtotal, &item.call("getSubtotal", &[])?)
        }),
        &Value::from(0),
    ])
}

/// `setLocaleCode()`.
fn set_locale_code(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    assert::string(&[locale_code])?;
    this.set("localeCode", locale_code.clone())?;
    Ok(Value::Null)
}

/// `addPromotion()`.
fn add_promotion(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    if !this.call("hasPromotion", &[promotion])?.is_truthy() {
        this.get("promotions")?.call("add", &[promotion])?;
    }
    Ok(Value::Null)
}

/// `removePromotion()`.
fn remove_promotion(this: &Value, args: &[Value]) -> Outcome {
    let promotion = &args[0];
    if this.call("hasPromotion", &[promotion])?.is_truthy() {
        this.get("promotions")?
            .call("removeElement", &[promotion])?;
    }
    Ok(Value::Null)
}

/// `getTaxTotal()`.
fn get_tax_total(this: &Value, _: &[Value]) -> Outcome {
    let mut tax_total = Value::from(0);
    for (_, tax_adjustment) in this
        .call("getAdjustments", &[&Value::from("tax")])?
        .pairs()?
    {
        tax_total = ops::add(&tax_total, &tax_adjustment.call("getAmount", &[])?)?;
    }
    for (_, item) in this.get("items")?.pairs()? {
        assert::is_instance_of(&[
            &item,
            &Value::from(r"Sylius\Component\Core\Model\OrderItemInterface"),
        ])?;
        tax_total = ops::add(&tax_total, &item.call("getTaxTotal", &[])?)?;
    }
    Ok(tax_total)
}

/// `getShippingTaxTotal()`.
fn get_shipping_tax_total(this: &Value, _: &[Value]) -> Outcome {
    let mut shipping_tax_total = Value::from(0);
    for (_, shipping_adjustment) in this
        .call("getAdjustments", &[&Value::from("shipping")])?
        .pairs()?
    {
        shipping_tax_total = ops::add(
            &shipping_tax_total,
            &shipping_adjustment.call("getAmount", &[])?,
        )?;
    }
    Ok(shipping_tax_total)
}

/// `getTaxExcludedTotal()`.
fn get_tax_excluded_total(this: &Value, _: &[Value]) -> Outcome {
    php::array_reduce(&[
        &this
            .call("getAdjustmentsRecursively", &[&Value::from("tax")])?
            .call("toArray", &[])?,
        &php::closure(move |args| {
            let total = &args[0];
            let adjustment = &args[1];
            Ok(if adjustment.call("isNeutral", &[])?.is_truthy() {
                total.clone()
            } else {
                ops::add(total, &adjustment.call("getAmount", &[])?)?
            })
        }),
        &Value::from(0),
    ])
}

/// `getTaxIncludedTotal()`.
fn get_tax_included_total(this: &Value, _: &[Value]) -> Outcome {
    php::array_reduce(&[
        &this
            .call("getAdjustmentsRecursively", &[&Value::from("tax")])?
            .call("toArray", &[])?,
        &php::closure(move |args| {
            let total = &args[0];
            let adjustment = &args[1];
            Ok(if adjustment.call("isNeutral", &[])?.is_truthy() {
                ops::add(total, &adjustment.call("getAmount", &[])?)?
            } else {
                total.clone()
            })
        }),
        &Value::from(0),
    ])
}

/// `getShippingTotal()`.
fn get_shipping_total(this: &Value, _: &[Value]) -> Outcome {
    let mut shipping_total = this.call("getAdjustmentsTotal", &[&Value::from("shipping")])?;
    shipping_total = ops::add(
        &shipping_total,
        &this.call(
            "getAdjustmentsTotal",
            &[&Value::from("order_shipping_promotion")],
        )?,
    )?;
    shipping_total = ops::add(
        &shipping_total,
        &this.call("getAdjustmentsTotal", &[&Value::from("tax")])?,
    )?;
    Ok(shipping_total)
}

/// `getOrderPromotionTotal()`.
fn get_order_promotion_total(this: &Value, _: &[Value]) -> Outcome {
    ops::add(
        &ops::add(
            &this.call(
                "getAdjustmentsTotalRecursively",
                &[&Value::from("order_promotion")],
            )?,
            &this.call(
                "getAdjustmentsTotalRecursively",
                &[&Value::from("order_item_promotion")],
            )?,
        )?,
        &this.call(
            "getAdjustmentsTotalRecursively",
            &[&Value::from("order_unit_promotion")],
        )?,
    )
}

/// `getOrderAndItemPromotionTotal()`.
fn get_order_and_item_promotion_total(this: &Value, _: &[Value]) -> Outcome {
    ops::add(
        &this.call(
            "getAdjustmentsTotalRecursively",
            &[&Value::from("order_promotion")],
        )?,
        &this.call(
            "getAdjustmentsTotalRecursively",
            &[&Value::from("order_item_promotion")],
        )?,
    )
}

/// `getShippingPromotionTotal()`.
fn get_shipping_promotion_total(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "getAdjustmentsTotalRecursively",
        &[&Value::from("order_shipping_promotion")],
    )
}

/// `getNonDiscountedItemsTotal()`.
fn get_non_discounted_items_total(this: &Value, _: &[Value]) -> Outcome {
    let mut total = Value::from(0);
    for (_, item) in this.get("items")?.pairs()? {
        let variant = item.call("getVariant", &[])?;
        if variant
            .call("getAppliedPromotionsForChannel", &[&this.get("channel")?])?
            .call("isEmpty", &[])?
            .is_truthy()
        {
            total = ops::add(&total, &item.call("getTotal", &[])?)?;
        }
    }
    Ok(total)
}
