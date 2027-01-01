//! `ThemeAwareTranslator`: a translator that asks for the locale of the
//! current theme.
//!
//! Upstream: sylius/theme-bundle src/Translation/ThemeAwareTranslator.php

use std::sync::Arc;

use php_class::Php;
use php2rs_compatibility_tools::value::{PhpArray, PhpString, Thrown, Value};
use symfony_dependency_injection::ClassRegistry;
use symfony_dependency_injection::bundle_support::service::{add_class, argument};
use symfony_dependency_injection::exception::Error;
use symfony_translation::data_collector_translator::TranslatorBag;
use symfony_translation::dependency_injection::services::{
    LOCALE_AWARE_INTERFACE, translator_bag_of, translator_bag_value,
};
use symfony_translation::dependency_injection::{TRANSLATOR_BAG_INTERFACE, TRANSLATOR_INTERFACE};
use symfony_translation::message_catalogue::MessageCatalogue;
use symfony_translation_contracts::TranslatorInterface;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Translation\ThemeAwareTranslator";

const TYPES: &[&str] = &[
    CLASS,
    TRANSLATOR_INTERFACE,
    TRANSLATOR_BAG_INTERFACE,
    r"Symfony\Component\HttpKernel\CacheWarmer\WarmableInterface",
    LOCALE_AWARE_INTERFACE,
];

/// Gives the class its constructor.
pub(crate) fn register(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[], |arguments| {
        make(arguments).map_err(|thrown| Error::from_thrown(&thrown))
    });
}

/// `new ThemeAwareTranslator($translator, $themeContext)`.
fn make(arguments: &PhpArray) -> Result<Value, Thrown> {
    let inner = argument(arguments, 0, "translator");
    let Some(translator) = translator_bag_of(&inner) else {
        let message = format!(
            "The translator \"{}\" must implement {TRANSLATOR_BAG_INTERFACE}.",
            inner.debug_type()
        );
        return Err(Thrown::new("InvalidArgumentException", message, 0));
    };
    let translator = Arc::new(ThemeAwareTranslator {
        translator,
        theme_context: argument(arguments, 1, "themeContext"),
    });
    let called = Arc::clone(&translator);
    Ok(translator_bag_value(
        TYPES,
        translator,
        Arc::new(move |name, arguments| {
            let name = name.to_ascii_lowercase();
            match name.as_str() {
                "trans" | "getlocale" => None,
                "setlocale" => Some(
                    arguments
                        .first()
                        .unwrap_or(&Value::Null)
                        .text()
                        .and_then(|locale| called.set_locale(&locale))
                        .map(|()| Value::Null),
                ),
                // `__call()`
                _ => inner.as_object()?.call_method(&name, arguments),
            }
        }),
    ))
}

struct ThemeAwareTranslator {
    translator: Arc<dyn TranslatorBag>,
    theme_context: Value,
}

impl ThemeAwareTranslator {
    /// `transformLocale()`.
    fn transform_locale(&self, locale: Option<&str>) -> Result<Option<String>, Thrown> {
        let theme = self.theme_context.call("getTheme", &[])?;
        if theme.is_null() {
            return Ok(locale.map(ToOwned::to_owned));
        }
        let locale = locale.map_or_else(|| self.translator.get_locale(), ToOwned::to_owned);
        let name = theme.call("getName", &[])?.text()?.replace('/', "-");
        Ok(Some(format!("{locale}@{name}")))
    }
}

impl TranslatorInterface for ThemeAwareTranslator {
    fn trans(
        &self,
        id: Option<&[u8]>,
        parameters: &PhpArray,
        domain: Option<&str>,
        locale: Option<&str>,
    ) -> Result<PhpString, Thrown> {
        let locale = self.transform_locale(locale)?;
        self.translator
            .trans(id, parameters, domain, locale.as_deref())
    }

    fn get_locale(&self) -> String {
        self.translator.get_locale()
    }
}

impl TranslatorBag for ThemeAwareTranslator {
    fn get_catalogue(&self, locale: Option<&str>) -> Result<MessageCatalogue, Thrown> {
        self.translator.get_catalogue(locale)
    }

    fn get_catalogues(&self) -> Vec<MessageCatalogue> {
        self.translator.get_catalogues()
    }

    fn set_locale(&self, locale: &str) -> Result<(), Thrown> {
        let locale = self.transform_locale(Some(locale))?.unwrap_or_default();
        self.translator.set_locale(&locale)
    }

    fn get_fallback_locales(&self) -> Option<Vec<String>> {
        self.translator.get_fallback_locales()
    }

    fn get_global_parameters(&self) -> Option<PhpArray> {
        self.translator.get_global_parameters()
    }

    fn warm_up(&self, cache_dir: &str, _: Option<&str>) -> Option<Result<Vec<String>, Thrown>> {
        self.translator.warm_up(cache_dir, None)
    }
}
