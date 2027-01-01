//! `PriceComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/PriceComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Product\PriceComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
.import(&[r"Sylius\Bundle\MoneyBundle\Formatter\MoneyFormatterInterface", r"Sylius\Component\Channel\Context\ChannelContextInterface", r"Sylius\Component\Core\Calculator\CatalogPricesCalculatorInterface", r"Sylius\Component\Core\Calculator\ProductVariantPricesCalculatorInterface", r"Sylius\Component\Core\Model\ProductVariantInterface", r"Sylius\Component\Currency\Context\CurrencyContextInterface", r"Sylius\Component\Currency\Converter\CurrencyConverterInterface", r"Sylius\Component\Locale\Context\LocaleContextInterface"])
.property("ProductVariantInterface $variant")
.property("?string $price = null")
.property("?string $originalPrice = null")
.property("bool $hasDiscount = false")
.property("protected readonly CatalogPricesCalculatorInterface|ProductVariantPricesCalculatorInterface $productVariantPricesCalculator")
.property("protected readonly MoneyFormatterInterface $moneyFormatter")
.property("protected readonly ChannelContextInterface $channelContext")
.property("protected readonly LocaleContextInterface $localeContext")
.property("protected readonly CurrencyContextInterface $currencyContext")
.property("protected readonly CurrencyConverterInterface $currencyConverter")
.method("__construct(\
                 CatalogPricesCalculatorInterface|ProductVariantPricesCalculatorInterface \
                 $productVariantPricesCalculator, MoneyFormatterInterface $moneyFormatter, \
                 ChannelContextInterface $channelContext, LocaleContextInterface \
                 $localeContext, CurrencyContextInterface $currencyContext, \
                 CurrencyConverterInterface $currencyConverter)", constructor)
.method("postMount(): void", post_mount)
.method("private convertPrice(int $price): int", convert_price)
.method("private formatPrice(int $price): string", format_price)
.attribute("", "AsTwigComponent", &[])
.attribute("$price", "ExposeInTemplate", &[])
.attribute("$originalPrice", "ExposeInTemplate", &[("name", "original_price".into())])
.attribute("$hasDiscount", "ExposeInTemplate", &[("name", "has_discount".into())])
.attribute("postMount", "PostMount", &[])
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantPricesCalculator", args[0].clone())?;
    this.set("moneyFormatter", args[1].clone())?;
    this.set("channelContext", args[2].clone())?;
    this.set("localeContext", args[3].clone())?;
    this.set("currencyContext", args[4].clone())?;
    this.set("currencyConverter", args[5].clone())?;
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
    let price = this.call(
        "convertPrice",
        &[&this.get("productVariantPricesCalculator")?.call(
            "calculate",
            &[
                &this.get("variant")?,
                &Value::from(
                    php_array!["channel" => this.get("channelContext")?.call("getChannel", &[])?],
                ),
            ],
        )?],
    )?;
    let original_price = this.call(
        "convertPrice",
        &[&this.get("productVariantPricesCalculator")?.call(
            "calculateOriginal",
            &[
                &this.get("variant")?,
                &Value::from(
                    php_array!["channel" => this.get("channelContext")?.call("getChannel", &[])?],
                ),
            ],
        )?],
    )?;
    this.set("price", this.call("formatPrice", &[&price])?)?;
    this.set(
        "originalPrice",
        this.call("formatPrice", &[&original_price])?,
    )?;
    this.set(
        "hasDiscount",
        Value::from(ops::less(&price, &original_price)),
    )?;
    Ok(Value::Null)
}

/// `convertPrice()`.
fn convert_price(this: &Value, args: &[Value]) -> Outcome {
    let price = &args[0];
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    this.get("currencyConverter")?.call(
        "convert",
        &[
            price,
            &channel.call("getBaseCurrency", &[])?.call("getCode", &[])?,
            &this.get("currencyContext")?.call("getCurrencyCode", &[])?,
        ],
    )
}

/// `formatPrice()`.
fn format_price(this: &Value, args: &[Value]) -> Outcome {
    let price = &args[0];
    this.get("moneyFormatter")?.call(
        "format",
        &[
            price,
            &this.get("currencyContext")?.call("getCurrencyCode", &[])?,
            &this.get("localeContext")?.call("getLocaleCode", &[])?,
        ],
    )
}
