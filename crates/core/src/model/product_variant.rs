//! `ProductVariant`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ProductVariant.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ProductVariant";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one list, as in the PHP class")]
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Product\Model\ProductVariant")
        .implements(&[
            r"Sylius\Component\Core\Model\ProductVariantInterface",
            r"Doctrine\Common\Comparable",
            "Stringable",
            r"Sylius\Component\Core\Model\ProductImagesAwareInterface",
            r"Sylius\Resource\Model\VersionedInterface",
            r"Sylius\Component\Taxation\Model\TaxableInterface",
            r"Sylius\Component\Inventory\Model\StockableInterface",
            r"Sylius\Component\Shipping\Model\ShippableInterface",
        ])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Shipping\Model\ShippingCategoryInterface",
            r"Sylius\Component\Taxation\Model\TaxCategoryInterface",
        ])
        .property("protected $version = 1")
        .property("protected $onHold = 0")
        .property("protected $onHand = 0")
        .property("protected $tracked = false")
        .property("protected $weight")
        .property("protected $width")
        .property("protected $height")
        .property("protected $depth")
        .property("protected $taxCategory")
        .property("protected $shippingCategory")
        .property("protected $channelPricings")
        .property("protected $shippingRequired = true")
        .property("protected $images")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getVersion(): ?int", "version")
        .setter("setVersion(?int $version): void", "version")
        .method("isInStock(): bool", is_in_stock)
        .getter("getOnHold(): ?int", "onHold")
        .setter("setOnHold(?int $onHold): void", "onHold")
        .getter("getOnHand(): ?int", "onHand")
        .method("setOnHand(?int $onHand): void", set_on_hand)
        .getter("isTracked(): bool", "tracked")
        .setter("setTracked(bool $tracked): void", "tracked")
        .method("getInventoryName(): ?string", get_inventory_name)
        .getter(
            "getShippingCategory(): ?ShippingCategoryInterface",
            "shippingCategory",
        )
        .setter(
            "setShippingCategory(?ShippingCategoryInterface $shippingCategory): void",
            "shippingCategory",
        )
        .getter("getWeight(): ?float", "weight")
        .setter("setWeight(?float $weight): void", "weight")
        .getter("getWidth(): ?float", "width")
        .setter("setWidth(?float $width): void", "width")
        .getter("getHeight(): ?float", "height")
        .setter("setHeight(?float $height): void", "height")
        .getter("getDepth(): ?float", "depth")
        .setter("setDepth(?float $depth): void", "depth")
        .method("getShippingWeight(): ?float", get_shipping_weight)
        .method("getShippingWidth(): ?float", get_shipping_width)
        .method("getShippingHeight(): ?float", get_shipping_height)
        .method("getShippingDepth(): ?float", get_shipping_depth)
        .method("getShippingVolume(): ?float", get_shipping_volume)
        .getter("getTaxCategory(): ?TaxCategoryInterface", "taxCategory")
        .setter(
            "setTaxCategory(?TaxCategoryInterface $category): void",
            "taxCategory",
        )
        .getter("getChannelPricings(): Collection", "channelPricings")
        .method(
            "getChannelPricingForChannel(ChannelInterface $channel): ?ChannelPricingInterface",
            get_channel_pricing_for_channel,
        )
        .method(
            "hasChannelPricingForChannel(ChannelInterface $channel): bool",
            has_channel_pricing_for_channel,
        )
        .contains(
            "hasChannelPricing(ChannelPricingInterface $channelPricing): bool",
            "channelPricings",
        )
        .method(
            "addChannelPricing(ChannelPricingInterface $channelPricing): void",
            add_channel_pricing,
        )
        .method(
            "removeChannelPricing(ChannelPricingInterface $channelPricing): void",
            remove_channel_pricing,
        )
        .getter("isShippingRequired(): bool", "shippingRequired")
        .setter(
            "setShippingRequired(bool $shippingRequired): void",
            "shippingRequired",
        )
        .method(
            "getAppliedPromotionsForChannel(ChannelInterface $channel): Collection",
            get_applied_promotions_for_channel,
        )
        .method("getImages(): Collection", get_images)
        .method(
            "getImagesByType(string $type): Collection",
            get_images_by_type,
        )
        .not_empty("hasImages(): bool", "images")
        .contains("hasImage(ProductImageInterface $image): bool", "images")
        .method("addImage(ProductImageInterface $image): void", add_image)
        .method(
            "removeImage(ProductImageInterface $image): void",
            remove_image,
        )
        .method("compareTo($other): int", compare_to)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Component\Product\Model\ProductVariant",
        "__construct",
        &[],
    )?;
    this.set("channelPricings", collection::empty())?;
    this.set("images", collection::empty())?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    let mut string = php::strval(&this.call("getProduct", &[])?.call("getName", &[])?)?;
    if !this
        .call("getOptionValues", &[])?
        .call("isEmpty", &[])?
        .is_truthy()
    {
        string = php::concat(&[&string, &Value::from("(")])?;
        for (_, option) in this.call("getOptionValues", &[])?.pairs()? {
            string = php::concat(&[
                &string,
                &option.call("getOption", &[])?.call("getName", &[])?,
                &Value::from(": "),
                &option.call("getValue", &[])?,
                &Value::from(", "),
            ])?;
        }
        string = php::concat(&[
            &php::substr(&[&string, &Value::from(0), &Value::from(-2)])?,
            &Value::from(")"),
        ])?;
    }
    Ok(string)
}

/// `isInStock()`.
fn is_in_stock(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(ops::less(
        &Value::from(0),
        &this.get("onHand")?,
    )))
}

/// `setOnHand()`.
fn set_on_hand(this: &Value, args: &[Value]) -> Outcome {
    let on_hand = &args[0];
    this.set(
        "onHand",
        if ops::less(on_hand, &Value::from(0)) {
            Value::from(0)
        } else {
            on_hand.clone()
        },
    )?;
    Ok(Value::Null)
}

/// `getInventoryName()`.
fn get_inventory_name(this: &Value, _: &[Value]) -> Outcome {
    this.call("getProduct", &[])?.call("getName", &[])
}

/// `getShippingWeight()`.
fn get_shipping_weight(this: &Value, _: &[Value]) -> Outcome {
    this.call("getWeight", &[])
}

/// `getShippingWidth()`.
fn get_shipping_width(this: &Value, _: &[Value]) -> Outcome {
    this.call("getWidth", &[])
}

/// `getShippingHeight()`.
fn get_shipping_height(this: &Value, _: &[Value]) -> Outcome {
    this.call("getHeight", &[])
}

/// `getShippingDepth()`.
fn get_shipping_depth(this: &Value, _: &[Value]) -> Outcome {
    this.call("getDepth", &[])
}

/// `getShippingVolume()`.
fn get_shipping_volume(this: &Value, _: &[Value]) -> Outcome {
    ops::mul(
        &ops::mul(&this.get("depth")?, &this.get("height")?)?,
        &this.get("width")?,
    )
}

/// `getChannelPricingForChannel()`.
fn get_channel_pricing_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    if this
        .get("channelPricings")?
        .call("containsKey", &[&channel.call("getCode", &[])?])?
        .is_truthy()
    {
        return this
            .get("channelPricings")?
            .call("get", &[&channel.call("getCode", &[])?]);
    }
    Ok(Value::Null)
}

/// `hasChannelPricingForChannel()`.
fn has_channel_pricing_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    Ok(Value::from(
        !this
            .call("getChannelPricingForChannel", &[channel])?
            .is_null(),
    ))
}

/// `addChannelPricing()`.
fn add_channel_pricing(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    if !this
        .call("hasChannelPricing", &[channel_pricing])?
        .is_truthy()
    {
        channel_pricing.call("setProductVariant", &[this])?;
        this.get("channelPricings")?.call(
            "set",
            &[
                &channel_pricing.call("getChannelCode", &[])?,
                channel_pricing,
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `removeChannelPricing()`.
fn remove_channel_pricing(this: &Value, args: &[Value]) -> Outcome {
    let channel_pricing = &args[0];
    if this
        .call("hasChannelPricing", &[channel_pricing])?
        .is_truthy()
    {
        channel_pricing.call("setProductVariant", &[&Value::Null])?;
        this.get("channelPricings")?
            .call("remove", &[&channel_pricing.call("getChannelCode", &[])?])?;
    }
    Ok(Value::Null)
}

/// `getAppliedPromotionsForChannel()`.
fn get_applied_promotions_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let channel_pricing = this.call("getChannelPricingForChannel", &[channel])?;
    Ok(if channel_pricing.is_null() {
        collection::empty()
    } else {
        channel_pricing.call("getAppliedPromotions", &[])?
    })
}

/// `getImages()`.
fn get_images(this: &Value, _: &[Value]) -> Outcome {
    this.get("images")
}

/// `getImagesByType()`.
fn get_images_by_type(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let images_by_type = this.get("images")?.call(
        "filter",
        &[&{
            let type_ = type_.clone();
            php::closure(move |args| {
                let image = &args[0];
                Ok(Value::from(same(&type_, &image.call("getType", &[])?)))
            })
        }],
    )?;
    assert::all_is_instance_of(&[
        &images_by_type,
        &Value::from(r"Sylius\Component\Core\Model\ImageInterface"),
    ])?;
    Ok(images_by_type)
}

/// `addImage()`.
fn add_image(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    if this.call("hasImage", &[image])?.is_truthy() {
        return Ok(Value::Null);
    }
    image.call("setOwner", &[&this.call("getProduct", &[])?])?;
    image.call("addProductVariant", &[this])?;
    this.get("images")?.call("add", &[image])?;
    Ok(Value::Null)
}

/// `removeImage()`.
fn remove_image(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    if this.call("hasImage", &[image])?.is_truthy() {
        this.get("images")?.call("removeElement", &[image])?;
    }
    Ok(Value::Null)
}

/// `compareTo()`.
fn compare_to(this: &Value, args: &[Value]) -> Outcome {
    let other = &args[0];
    Ok(if same(&this.get("code")?, &other.call("getCode", &[])?) {
        Value::from(0)
    } else {
        Value::from(1)
    })
}
