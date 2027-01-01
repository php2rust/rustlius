//! `ChannelBasedProductTranslationProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Provider/ChannelBasedProductTranslationProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Provider\ChannelBasedProductTranslationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\Provider\ChannelBasedProductTranslationProviderInterface",
        ])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Model\ProductTranslationInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
        ])
        .property("private LocaleContextInterface $localeContext")
        .method(
            "__construct(LocaleContextInterface $localeContext)",
            constructor,
        )
        .method(
            "provide(\
                 ProductInterface $product, ChannelInterface $channel): \
                 ?ProductTranslationInterface",
            provide,
        )
        .method(
            "private findTranslationWithSlugForLocales(\
                 Collection $productTranslations, array $localeCodes): \
                 ?ProductTranslationInterface",
            find_translation_with_slug_for_locales,
        )
        .method(
            "private getLocalesCodesEnabledInChannel(ChannelInterface $channel): array",
            get_locales_codes_enabled_in_channel,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeContext", args[0].clone())?;
    Ok(Value::Null)
}

/// `provide()`.
fn provide(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let channel = &args[1];
    let product_translations = product.call("getTranslations", &[])?;
    let context_locale_code = this.get("localeContext")?.call("getLocaleCode", &[])?;
    let mut product_translation = this.call(
        "findTranslationWithSlugForLocales",
        &[
            &product_translations,
            &Value::from(php_array![context_locale_code.clone()]),
        ],
    )?;
    if !product_translation.is_null() {
        return Ok(product_translation);
    }
    let channel_default_locale_code = channel
        .call("getDefaultLocale", &[])?
        .call("getCode", &[])?;
    product_translation = this.call(
        "findTranslationWithSlugForLocales",
        &[
            &product_translations,
            &Value::from(php_array![channel_default_locale_code.clone()]),
        ],
    )?;
    if !product_translation.is_null() {
        return Ok(product_translation);
    }
    let locales_enabled_in_channel = this.call("getLocalesCodesEnabledInChannel", &[channel])?;
    product_translation = this.call(
        "findTranslationWithSlugForLocales",
        &[&product_translations, &locales_enabled_in_channel],
    )?;
    Ok(product_translation)
}

/// `findTranslationWithSlugForLocales()`.
fn find_translation_with_slug_for_locales(_: &Value, args: &[Value]) -> Outcome {
    let product_translations = &args[0];
    let locale_codes = &args[1];
    for (_, product_translation) in product_translations.pairs()? {
        let is_locale_code_matching =
            php::in_array(&[&product_translation.call("getLocale", &[])?, locale_codes])?;
        let is_slug_present = Value::from(
            !same(&Value::from(""), &product_translation.call("getSlug", &[])?)
                && !product_translation.call("getSlug", &[])?.is_null(),
        );
        if is_locale_code_matching.is_truthy() && is_slug_present.is_truthy() {
            return Ok(product_translation);
        }
    }
    Ok(Value::Null)
}

/// `getLocalesCodesEnabledInChannel()`.
fn get_locales_codes_enabled_in_channel(_: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    channel
        .call("getLocales", &[])?
        .call(
            "map",
            &[&php::closure(move |args| {
                let locale = &args[0];
                locale.call("getCode", &[])
            })],
        )?
        .call("toArray", &[])
}
