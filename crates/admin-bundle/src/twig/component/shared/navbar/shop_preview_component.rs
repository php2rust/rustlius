//! `ShopPreviewComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shared/Navbar/ShopPreviewComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Shared\Navbar\ShopPreviewComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface"])
        .property("protected readonly ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(ChannelRepositoryInterface $channelRepository)",
            constructor,
        )
        .method("getChannels(): array", get_channels)
        .attribute(
            "getChannels",
            "ExposeInTemplate",
            &[("name", "channels".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getChannels()`.
fn get_channels(this: &Value, _: &[Value]) -> Outcome {
    this.get("channelRepository")?.call("findEnabled", &[])
}
