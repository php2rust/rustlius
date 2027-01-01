//! `Translator`: the translator of Symfony with the translations of the
//! themes, whose locales have the name of the theme behind an `@`.
//!
//! Upstream: sylius/theme-bundle src/Translation/Translator.php

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use php_class::Php;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use symfony_dependency_injection::ClassRegistry;
use symfony_dependency_injection::bundle_support::service::{add_class, argument, typed_argument};
use symfony_dependency_injection::exception::{Error, Result as ContainerResult};
use symfony_translation::dependency_injection::services::{
    LOCALE_AWARE_INTERFACE, MessageFormatterObject, translator_bag_value,
};
use symfony_translation::dependency_injection::translator_object::call_translator_method;
use symfony_translation::dependency_injection::{TRANSLATOR_BAG_INTERFACE, TRANSLATOR_INTERFACE};
use symfony_translation::loader::LoaderObject;
use symfony_translation::{Translator as BaseTranslator, TranslatorSubclass};

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Translation\Translator";

const TYPES: &[&str] = &[
    CLASS,
    r"Symfony\Component\Translation\Translator",
    TRANSLATOR_INTERFACE,
    TRANSLATOR_BAG_INTERFACE,
    LOCALE_AWARE_INTERFACE,
    r"Symfony\Component\HttpKernel\CacheWarmer\WarmableInterface",
];

/// Gives the class its constructor.
pub(crate) fn register(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[], |arguments| {
        make(arguments).map_err(|thrown| Error::from_thrown(&thrown))
    });
}

/// What the class adds to the translator of Symfony.
struct Themes {
    loader_provider: Value,
    resource_provider: Value,
    has_resources: AtomicBool,
}

impl Themes {
    /// `addResources()`.
    fn add_resources(&self, translator: &BaseTranslator) -> Result<(), Thrown> {
        if self.has_resources.swap(true, Ordering::Relaxed) {
            return Ok(());
        }
        let resources = self.resource_provider.call("getResources", &[])?;
        for (_, resource) in resources.pairs()? {
            let text = |method: &str| resource.call(method, &[])?.text();
            translator.add_resource(
                &text("getFormat")?,
                resource.call("getName", &[])?,
                &text("getLocale")?,
                Some(&text("getDomain")?),
            )?;
        }
        Ok(())
    }

    /// `addLoaders()`.
    fn add_loaders(&self, translator: &BaseTranslator) -> Result<(), Thrown> {
        for (alias, loader) in self.loader_provider.call("getLoaders", &[])?.pairs()? {
            if let Some(loader) = LoaderObject::of(&loader) {
                translator.add_loader(&alias.text()?, loader);
            }
        }
        Ok(())
    }
}

impl TranslatorSubclass for Themes {
    fn before_initialize_catalogue(&self, translator: &BaseTranslator) -> Result<(), Thrown> {
        self.add_resources(translator)?;
        self.add_loaders(translator)
    }

    fn compute_fallback_locales(
        &self,
        locale: &str,
        computed: Vec<String>,
    ) -> Result<Vec<String>, Thrown> {
        Ok(fallback_locales(locale, computed))
    }
}

/// `computeFallbackLocales()`: each fallback with the theme of `locale`,
/// then without it.
fn fallback_locales(locale: &str, computed: Vec<String>) -> Vec<String> {
    let modifier = locale.rfind('@').map_or("", |at| &locale[at..]);
    let plain = if modifier.is_empty() {
        locale.to_owned()
    } else {
        locale.replace(modifier, "")
    };
    let mut fallbacks: Vec<String> = Vec::new();
    let mut add = |fallback: String| {
        if !fallbacks.contains(&fallback) {
            fallbacks.push(fallback);
        }
    };
    for fallback in std::iter::once(plain).chain(computed) {
        if fallback == locale {
            continue;
        }
        let themed = format!("{fallback}{modifier}");
        if !modifier.is_empty() && themed != locale {
            add(themed);
        }
        add(fallback);
    }
    fallbacks
}

/// `warmUp()`.
fn warm_up(translator: &BaseTranslator, themes: &Themes, has_cache: bool) -> Result<Value, Thrown> {
    if has_cache {
        let mut locales = translator.get_fallback_locales();
        locales.push(translator.get_locale());
        let own = themes.resource_provider.call("getResourcesLocales", &[])?;
        for (_, locale) in own.pairs()? {
            locales.push(locale.text()?);
        }
        let mut done: Vec<String> = Vec::new();
        for locale in locales {
            if done.contains(&locale) {
                continue;
            }
            translator.unset_catalogue(&locale);
            translator.load_catalogue(&locale)?;
            done.push(locale);
        }
    }
    Ok(PhpArray::new().into())
}

/// `new Translator($loaderProvider, $resourceProvider, $messageFormatter,
/// $locale, $options)`.
fn make(arguments: &PhpArray) -> Result<Value, Thrown> {
    let formatter: ContainerResult<_> = typed_argument(
        arguments,
        CLASS,
        (2, "messageFormatter"),
        r"Symfony\Component\Translation\Formatter\MessageFormatterInterface",
        MessageFormatterObject::of,
    );
    let formatter = formatter.map_err(symfony_dependency_injection::exception::to_thrown)?;
    let given = |index, name| argument(arguments, index, name);
    let mut options = PhpArray::new();
    options.insert("cache_dir", Value::Null);
    options.insert("debug", false.into());
    let mut unknown = Vec::new();
    for (name, value) in given(4, "options").pairs()? {
        let name = name.text()?;
        if options.get(&name.as_str().into()).is_none() {
            unknown.push(name.clone());
        }
        options.insert(name.as_str(), value);
    }
    if !unknown.is_empty() {
        let message = format!(
            "The Translator does not support the following options: '{}'.",
            unknown.join("', '")
        );
        return Err(Thrown::new("InvalidArgumentException", message, 0));
    }
    let option = |name: &str| options.get(&name.into()).cloned().unwrap_or_default();
    let directory = option("cache_dir");
    let directory = (!directory.is_null())
        .then(|| directory.text())
        .transpose()?;
    let is_debug = option("debug").is_truthy();
    let themes = Arc::new(Themes {
        loader_provider: given(0, "loaderProvider"),
        resource_provider: given(1, "resourceProvider"),
        has_resources: AtomicBool::new(false),
    });
    let translator = BaseTranslator::new(
        &given(3, "locale").text()?,
        Some(formatter),
        directory.as_deref().map(str::as_bytes),
        is_debug,
        PhpArray::new(),
    )?
    .with_subclass(Arc::clone(&themes) as Arc<dyn TranslatorSubclass>);
    let has_cache = directory.is_some();
    if has_cache && is_debug {
        themes.add_resources(&translator)?;
    }
    let translator = Arc::new(translator);
    let called = Arc::clone(&translator);
    Ok(translator_bag_value(
        TYPES,
        translator,
        Arc::new(move |name, arguments| {
            if name.eq_ignore_ascii_case("warmUp") {
                return Some(warm_up(&called, &themes, has_cache));
            }
            call_translator_method(&called, name, arguments)
        }),
    ))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::fallback_locales;

    /// The cases of `TranslatorFallbackLocalesTest` of the bundle have the
    /// same rule: with the theme first.
    #[rstest]
    #[case::without_a_theme("en_US", &["en"], &["en"])]
    #[case::with_a_theme("en_US@shop", &["en"], &["en_US", "en@shop", "en"])]
    #[case::the_language_of_a_theme("en@shop", &["en"], &["en"])]
    fn a_theme_has_its_own_fallback_locales(
        #[case] locale: &str,
        #[case] computed: &[&str],
        #[case] expected: &[&str],
    ) {
        let computed = computed.iter().map(ToString::to_string).collect();
        assert_eq!(fallback_locales(locale, computed), expected);
    }
}
