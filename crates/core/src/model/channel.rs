//! `Channel`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Channel.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Channel";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one list, as in the PHP class")]
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Channel\Model\Channel")
        .implements(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Locale\Model\LocalesAwareInterface",
            r"Sylius\Component\Currency\Model\CurrenciesAwareInterface",
        ])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Addressing\Model\CountryInterface",
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Currency\Model\CurrencyInterface",
            r"Sylius\Component\Locale\Model\LocaleInterface",
        ])
        .property("protected $baseCurrency")
        .property("protected $defaultLocale")
        .property("protected $defaultTaxZone")
        .property("protected $taxCalculationStrategy")
        .property("protected $currencies")
        .property("protected $locales")
        .property("protected $countries")
        .property("protected $themeName")
        .property("protected $contactEmail")
        .property("protected $contactPhoneNumber")
        .property("protected $skippingShippingStepAllowed = false")
        .property("protected $skippingPaymentStepAllowed = false")
        .property("protected $accountVerificationRequired = true")
        .property("protected bool $shippingAddressInCheckoutRequired = false")
        .property("protected $shopBillingData")
        .property("protected $menuTaxon")
        .property("protected ?ChannelPriceHistoryConfigInterface $channelPriceHistoryConfig = null")
        .method("__construct()", constructor)
        .getter("getBaseCurrency(): ?CurrencyInterface", "baseCurrency")
        .setter(
            "setBaseCurrency(?CurrencyInterface $currency): void",
            "baseCurrency",
        )
        .getter("getDefaultLocale(): ?LocaleInterface", "defaultLocale")
        .setter(
            "setDefaultLocale(?LocaleInterface $locale): void",
            "defaultLocale",
        )
        .getter("getDefaultTaxZone(): ?ZoneInterface", "defaultTaxZone")
        .setter(
            "setDefaultTaxZone(?ZoneInterface $defaultTaxZone): void",
            "defaultTaxZone",
        )
        .getter(
            "getTaxCalculationStrategy(): ?string",
            "taxCalculationStrategy",
        )
        .setter(
            "setTaxCalculationStrategy(?string $taxCalculationStrategy): void",
            "taxCalculationStrategy",
        )
        .getter("getCurrencies(): Collection", "currencies")
        .method(
            "addCurrency(CurrencyInterface $currency): void",
            add_currency,
        )
        .method(
            "removeCurrency(CurrencyInterface $currency): void",
            remove_currency,
        )
        .contains(
            "hasCurrency(CurrencyInterface $currency): bool",
            "currencies",
        )
        .getter("getLocales(): Collection", "locales")
        .method("addLocale(LocaleInterface $locale): void", add_locale)
        .method("removeLocale(LocaleInterface $locale): void", remove_locale)
        .contains("hasLocale(LocaleInterface $locale): bool", "locales")
        .getter("getCountries(): Collection", "countries")
        .method("addCountry(CountryInterface $country): void", add_country)
        .method(
            "removeCountry(CountryInterface $country): void",
            remove_country,
        )
        .contains("hasCountry(CountryInterface $country): bool", "countries")
        .getter("getThemeName(): ?string", "themeName")
        .setter("setThemeName(?string $themeName): void", "themeName")
        .getter("getContactEmail(): ?string", "contactEmail")
        .setter(
            "setContactEmail(?string $contactEmail): void",
            "contactEmail",
        )
        .getter("getContactPhoneNumber(): ?string", "contactPhoneNumber")
        .setter(
            "setContactPhoneNumber(?string $contactPhoneNumber): void",
            "contactPhoneNumber",
        )
        .getter(
            "isSkippingShippingStepAllowed(): bool",
            "skippingShippingStepAllowed",
        )
        .setter(
            "setSkippingShippingStepAllowed(bool $skippingShippingStepAllowed): void",
            "skippingShippingStepAllowed",
        )
        .getter(
            "isSkippingPaymentStepAllowed(): bool",
            "skippingPaymentStepAllowed",
        )
        .setter(
            "setSkippingPaymentStepAllowed(bool $skippingPaymentStepAllowed): void",
            "skippingPaymentStepAllowed",
        )
        .getter(
            "isAccountVerificationRequired(): bool",
            "accountVerificationRequired",
        )
        .setter(
            "setAccountVerificationRequired(bool $accountVerificationRequired): void",
            "accountVerificationRequired",
        )
        .getter(
            "isShippingAddressInCheckoutRequired(): bool",
            "shippingAddressInCheckoutRequired",
        )
        .setter(
            "setShippingAddressInCheckoutRequired(bool $shippingAddressInCheckoutRequired): void",
            "shippingAddressInCheckoutRequired",
        )
        .getter(
            "getShopBillingData(): ?ShopBillingDataInterface",
            "shopBillingData",
        )
        .setter(
            "setShopBillingData(ShopBillingDataInterface $shopBillingData): void",
            "shopBillingData",
        )
        .getter(
            r"getMenuTaxon(): ?\Sylius\Component\Taxonomy\Model\TaxonInterface",
            "menuTaxon",
        )
        .setter(
            r"setMenuTaxon(?\Sylius\Component\Taxonomy\Model\TaxonInterface $menuTaxon): void",
            "menuTaxon",
        )
        .getter(
            "getChannelPriceHistoryConfig(): ?ChannelPriceHistoryConfigInterface",
            "channelPriceHistoryConfig",
        )
        .setter(
            "setChannelPriceHistoryConfig(\
                 ChannelPriceHistoryConfigInterface $channelPriceHistoryConfig): void",
            "channelPriceHistoryConfig",
        )
        .method("getEnabledCountries(): Collection", get_enabled_countries)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Component\Channel\Model\Channel",
        "__construct",
        &[],
    )?;
    this.set("currencies", collection::empty())?;
    this.set("locales", collection::empty())?;
    this.set("countries", collection::empty())?;
    Ok(Value::Null)
}

/// `addCurrency()`.
fn add_currency(this: &Value, args: &[Value]) -> Outcome {
    let currency = &args[0];
    if !this.call("hasCurrency", &[currency])?.is_truthy() {
        this.get("currencies")?.call("add", &[currency])?;
    }
    Ok(Value::Null)
}

/// `removeCurrency()`.
fn remove_currency(this: &Value, args: &[Value]) -> Outcome {
    let currency = &args[0];
    if this.call("hasCurrency", &[currency])?.is_truthy() {
        this.get("currencies")?.call("removeElement", &[currency])?;
    }
    Ok(Value::Null)
}

/// `addLocale()`.
fn add_locale(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    if !this.call("hasLocale", &[locale])?.is_truthy() {
        this.get("locales")?.call("add", &[locale])?;
    }
    Ok(Value::Null)
}

/// `removeLocale()`.
fn remove_locale(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    if this.call("hasLocale", &[locale])?.is_truthy() {
        this.get("locales")?.call("removeElement", &[locale])?;
    }
    Ok(Value::Null)
}

/// `addCountry()`.
fn add_country(this: &Value, args: &[Value]) -> Outcome {
    let country = &args[0];
    if !this.call("hasCountry", &[country])?.is_truthy() {
        this.get("countries")?.call("add", &[country])?;
    }
    Ok(Value::Null)
}

/// `removeCountry()`.
fn remove_country(this: &Value, args: &[Value]) -> Outcome {
    let country = &args[0];
    if this.call("hasCountry", &[country])?.is_truthy() {
        this.get("countries")?.call("removeElement", &[country])?;
    }
    Ok(Value::Null)
}

/// `getEnabledCountries()`.
fn get_enabled_countries(this: &Value, _: &[Value]) -> Outcome {
    this.call("getCountries", &[])?.call(
        "filter",
        &[&php::closure(move |args| {
            let country = &args[0];
            Ok(Value::from(same(
                &Value::from(true),
                &country.call("isEnabled", &[])?,
            )))
        })],
    )
}
