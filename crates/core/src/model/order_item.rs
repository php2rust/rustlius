//! `OrderItem`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/OrderItem.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\OrderItem";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Order\Model\OrderItem")
        .implements(&[
            r"Sylius\Component\Core\Model\OrderItemInterface",
            r"Sylius\Resource\Model\VersionedInterface",
        ])
        .property("protected $version = 1")
        .property("protected $variant")
        .property("protected $productName")
        .property("protected $variantName")
        .getter("getVersion(): ?int", "version")
        .setter("setVersion(?int $version): void", "version")
        .getter("getVariant(): ?ProductVariantInterface", "variant")
        .setter(
            "setVariant(?ProductVariantInterface $variant): void",
            "variant",
        )
        .method("getProduct(): ?ProductInterface", get_product)
        .method("getProductName(): ?string", get_product_name)
        .setter("setProductName(?string $productName): void", "productName")
        .method("getVariantName(): ?string", get_variant_name)
        .setter("setVariantName(?string $variantName): void", "variantName")
        .method(
            r"equals(\Sylius\Component\Order\Model\OrderItemInterface $orderItem): bool",
            equals,
        )
        .method("getTaxTotal(): int", get_tax_total)
        .method("getDiscountedUnitPrice(): int", get_discounted_unit_price)
        .method(
            "getFullDiscountedUnitPrice(): int",
            get_full_discounted_unit_price,
        )
        .method("getSubtotal(): int", get_subtotal)
        .register();
}

/// `getProduct()`.
fn get_product(this: &Value, _: &[Value]) -> Outcome {
    let product = this.get("variant")?.call("getProduct", &[])?;
    assert::null_or_is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
    ])?;
    Ok(product)
}

/// `getProductName()`.
fn get_product_name(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("productName")? {
        value if value.is_truthy() => value,
        _ => this
            .get("variant")?
            .call("getProduct", &[])?
            .call("getName", &[])?,
    })
}

/// `getVariantName()`.
fn get_variant_name(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("variantName")? {
        value if value.is_truthy() => value,
        _ => this.get("variant")?.call("getName", &[])?,
    })
}

/// `equals()`.
fn equals(this: &Value, args: &[Value]) -> Outcome {
    let order_item = &args[0];
    Ok(Value::from(
        this.call_of(
            r"Sylius\Component\Order\Model\OrderItem",
            "equals",
            &[order_item],
        )?
        .is_truthy()
            || (order_item.is_a(r"Sylius\Component\Core\Model\OrderItem")
                && same(&order_item.call("getVariant", &[])?, &this.get("variant")?)),
    ))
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
    for (_, unit) in this.get("units")?.pairs()? {
        assert::is_instance_of(&[
            &unit,
            &Value::from(r"Sylius\Component\Core\Model\OrderItemUnitInterface"),
        ])?;
        tax_total = ops::add(&tax_total, &unit.call("getTaxTotal", &[])?)?;
    }
    Ok(tax_total)
}

/// `getDiscountedUnitPrice()`.
fn get_discounted_unit_price(this: &Value, _: &[Value]) -> Outcome {
    if this.get("units")?.call("isEmpty", &[])?.is_truthy() {
        return this.get("unitPrice");
    }
    let first_unit = this.get("units")?.call("first", &[])?;
    assert::is_instance_of(&[
        &first_unit,
        &Value::from(r"Sylius\Component\Core\Model\OrderItemUnitInterface"),
    ])?;
    ops::add(
        &this.get("unitPrice")?,
        &first_unit.call(
            "getAdjustmentsTotal",
            &[&Value::from("order_unit_promotion")],
        )?,
    )
}

/// `getFullDiscountedUnitPrice()`.
fn get_full_discounted_unit_price(this: &Value, _: &[Value]) -> Outcome {
    if this.get("units")?.call("isEmpty", &[])?.is_truthy() {
        return this.get("unitPrice");
    }
    let first_unit = this.get("units")?.call("first", &[])?;
    assert::is_instance_of(&[
        &first_unit,
        &Value::from(r"Sylius\Component\Core\Model\OrderItemUnitInterface"),
    ])?;
    ops::add(
        &ops::add(
            &this.get("unitPrice")?,
            &first_unit.call(
                "getAdjustmentsTotal",
                &[&Value::from("order_unit_promotion")],
            )?,
        )?,
        &first_unit.call("getAdjustmentsTotal", &[&Value::from("order_promotion")])?,
    )
}

/// `getSubtotal()`.
fn get_subtotal(this: &Value, _: &[Value]) -> Outcome {
    php::array_reduce(&[
        &this.call("getUnits", &[])?.call("toArray", &[])?,
        &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let subtotal = &args[0];
                let unit = &args[1];
                ops::add(
                    &ops::add(subtotal, &this.get("unitPrice")?)?,
                    &unit.call(
                        "getAdjustmentsTotal",
                        &[&Value::from("order_unit_promotion")],
                    )?,
                )
            })
        },
        &Value::from(0),
    ])
}
