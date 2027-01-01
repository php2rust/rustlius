//! `ListComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/ListComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Product\ListComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Repository\ProductRepositoryInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
        ])
        .property("int $limit = 8")
        .property("protected readonly ProductRepositoryInterface $productRepository")
        .property("protected readonly LocaleContextInterface $localeContext")
        .property("protected readonly ChannelContextInterface $channelContext")
        .method(
            "__construct(\
                 ProductRepositoryInterface $productRepository, LocaleContextInterface \
                 $localeContext, ChannelContextInterface $channelContext)",
            constructor,
        )
        .method("getLatestProducts(): array", get_latest_products)
        .attribute("", "AsTwigComponent", &[])
        .attribute(
            "getLatestProducts",
            "ExposeInTemplate",
            &[("name", "latest_products".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productRepository", args[0].clone())?;
    this.set("localeContext", args[1].clone())?;
    this.set("channelContext", args[2].clone())?;
    Ok(Value::Null)
}

/// `getLatestProducts()`.
fn get_latest_products(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    let locale_code = this.get("localeContext")?.call("getLocaleCode", &[])?;
    this.get("productRepository")?.call(
        "findLatestByChannel",
        &[&channel, &locale_code, &this.get("limit")?],
    )
}
