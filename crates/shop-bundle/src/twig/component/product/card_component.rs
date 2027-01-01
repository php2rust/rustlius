//! `CardComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/CardComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Product\CardComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
.import(&[r"Doctrine\Common\Collections\Collection", r"Sylius\Component\Channel\Context\ChannelContextInterface", r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface", r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface", r"Sylius\Component\Core\Model\ProductInterface", r"Sylius\Component\Core\Model\ProductVariantInterface", r"Sylius\Component\Core\Repository\ProductRepositoryInterface", r"Sylius\Component\Locale\Context\LocaleContextInterface", r"Sylius\Component\Product\Resolver\ProductVariantResolverInterface"])
.property("?ProductInterface $product = null")
.property("?ProductVariantInterface $variant = null")
.property("?string $slug = null")
.property("protected readonly ProductRepositoryInterface $productRepository")
.property("protected readonly ProductVariantResolverInterface $productVariantResolver")
.property("protected readonly ChannelContextInterface $channelContext")
.property("protected readonly LocaleContextInterface $localeContext")
.property("protected readonly CatalogPricesCalculatorInterface|ProductVariantPricesCalculatorInterface $productVariantPricesCalculator")
.method("__construct(\
                 ProductRepositoryInterface $productRepository, ProductVariantResolverInterface \
                 $productVariantResolver, ChannelContextInterface $channelContext, \
                 LocaleContextInterface $localeContext, \
                 CatalogPricesCalculatorInterface|ProductVariantPricesCalculatorInterface \
                 $productVariantPricesCalculator)", constructor)
.method("postMount(): void", post_mount)
.method("getProductVariant(): ?ProductVariantInterface", get_product_variant)
.method("getAppliedPromotions(): Collection", get_applied_promotions)
.method("hasDiscount(): bool", has_discount)
.method("private setProductBySlug(string $slug): void", set_product_by_slug)
.attribute("", "AsTwigComponent", &[])
.attribute("$product", "ExposeInTemplate", &[("name", "product".into())])
.attribute("postMount", "PostMount", &[])
.attribute("getProductVariant", "ExposeInTemplate", &[("name", "variant".into())])
.attribute("getAppliedPromotions", "ExposeInTemplate", &[("name", "applied_promotions".into())])
.attribute("hasDiscount", "ExposeInTemplate", &[("name", "has_discount".into())])
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productRepository", args[0].clone())?;
    this.set("productVariantResolver", args[1].clone())?;
    this.set("channelContext", args[2].clone())?;
    this.set("localeContext", args[3].clone())?;
    this.set("productVariantPricesCalculator", args[4].clone())?;
    if !this
        .get("productVariantPricesCalculator")?
        .is_a(r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface")
    {
        php::trigger_deprecation(&[
            &Value::from("sylius/sylius"),
            &Value::from("2.3"),
            &Value::from(
                "Passing an instance of \"%s\" as $productVariantPricesCalculator is \
                 deprecated. It will require \"%s\" since Sylius 3.0.",
            ),
            &Value::from(
                r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface",
            ),
            &Value::from(r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface"),
        ])?;
    }
    Ok(Value::Null)
}

/// `postMount()`.
fn post_mount(this: &Value, _: &[Value]) -> Outcome {
    if this.get("product")?.is_null() && !this.get("slug")?.is_null() {
        this.call("setProductBySlug", &[&this.get("slug")?])?;
    }
    Ok(Value::Null)
}

/// `getProductVariant()`.
fn get_product_variant(this: &Value, _: &[Value]) -> Outcome {
    let mut variant = this
        .get("productVariantResolver")?
        .call("getVariant", &[&this.get("product")?])?;
    if !variant.is_a(r"Sylius\Component\Core\Model\ProductVariantInterface") {
        variant = this
            .get("product")?
            .call("getVariants", &[])?
            .call("first", &[])?;
    }
    if !variant.is_a(r"Sylius\Component\Core\Model\ProductVariantInterface") {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Product has no variants")],
        )?);
    }
    this.set("variant", variant.clone())?;
    this.get("variant")
}

/// `getAppliedPromotions()`.
fn get_applied_promotions(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    this.get("variant")?
        .call("getAppliedPromotionsForChannel", &[&channel])
}

/// `hasDiscount()`.
fn has_discount(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    let original_price = this.get("productVariantPricesCalculator")?.call(
        "calculateOriginal",
        &[
            &this.get("variant")?,
            &Value::from(php_array!["channel" => channel.clone()]),
        ],
    )?;
    let price = this.get("productVariantPricesCalculator")?.call(
        "calculate",
        &[
            &this.get("variant")?,
            &Value::from(php_array!["channel" => channel.clone()]),
        ],
    )?;
    Ok(Value::from(ops::less(&price, &original_price)))
}

/// `setProductBySlug()`.
fn set_product_by_slug(this: &Value, args: &[Value]) -> Outcome {
    let slug = &args[0];
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    this.set(
        "product",
        this.get("productRepository")?.call(
            "findOneByChannelAndSlug",
            &[
                &channel,
                &this.get("localeContext")?.call("getLocaleCode", &[])?,
                slug,
            ],
        )?,
    )?;
    Ok(Value::Null)
}
