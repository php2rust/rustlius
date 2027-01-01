//! `BySlugComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/BySlugComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Product\BySlugComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Repository\ProductRepositoryInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
        ])
        .property("string $slug = ''")
        .property("protected readonly ProductRepositoryInterface $productRepository")
        .property("protected readonly ChannelContextInterface $channelContext")
        .property("protected readonly LocaleContextInterface $localeContext")
        .method(
            "__construct(\
                 ProductRepositoryInterface $productRepository, ChannelContextInterface \
                 $channelContext, LocaleContextInterface $localeContext)",
            constructor,
        )
        .method("getProductBySlug(): ?ProductInterface", get_product_by_slug)
        .attribute("", "AsTwigComponent", &[])
        .attribute(
            "getProductBySlug",
            "ExposeInTemplate",
            &[("name", "product".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productRepository", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("localeContext", args[2].clone())?;
    Ok(Value::Null)
}

/// `getProductBySlug()`.
fn get_product_by_slug(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    this.get("productRepository")?.call(
        "findOneByChannelAndSlug",
        &[
            &channel,
            &this.get("localeContext")?.call("getLocaleCode", &[])?,
            &this.get("slug")?,
        ],
    )
}
