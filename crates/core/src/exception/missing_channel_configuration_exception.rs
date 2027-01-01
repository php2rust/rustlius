//! `MissingChannelConfigurationException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Exception/MissingChannelConfigurationException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Exception\MissingChannelConfigurationException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&[
            "Exception",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\ProductVariantInterface",
        ])
        .method(
            "__construct(string $message, ?Exception $previousException = null)",
            constructor,
        )
        .method(
            "static createForProductVariantChannelPricing(\
                 ProductVariantInterface $productVariant, ChannelInterface $channel): self",
            create_for_product_variant_channel_pricing,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous_exception = &args[1];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[message, &Value::from(0), previous_exception],
    )?;
    Ok(Value::Null)
}

/// `createForProductVariantChannelPricing()`.
fn create_for_product_variant_channel_pricing(_: &Value, args: &[Value]) -> Outcome {
    let product_variant = &args[0];
    let channel = &args[1];
    construct(
        r"Sylius\Component\Core\Exception\MissingChannelConfigurationException",
        &[&php::sprintf(&[
            &Value::from("Product variant %s has no price defined for channel %s"),
            &product_variant.call("getDescriptor", &[])?,
            &channel.call("getName", &[])?,
        ])?],
    )
}
