//! `TranslatableEntityLocaleAssigner`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Translation/TranslatableEntityLocaleAssigner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Translation\TranslatableEntityLocaleAssigner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Translation\TranslatableEntityLocaleAssignerInterface"])
        .import(&[
            r"Sylius\Component\Core\Checker\CLIContextCheckerInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
        ])
        .property("private LocaleContextInterface $localeContext")
        .property("private TranslationLocaleProviderInterface $translationLocaleProvider")
        .property("private CLIContextCheckerInterface $commandBasedChecker")
        .method(
            "__construct(\
                 LocaleContextInterface $localeContext, TranslationLocaleProviderInterface \
                 $translationLocaleProvider, CLIContextCheckerInterface $commandBasedChecker)",
            constructor,
        )
        .method(
            "assignLocale(TranslatableInterface $translatableEntity): void",
            assign_locale,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeContext", args[0].clone())?;
    this.set("translationLocaleProvider", args[1].clone())?;
    this.set("commandBasedChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `assignLocale()`.
fn assign_locale(this: &Value, args: &[Value]) -> Outcome {
    let translatable_entity = &args[0];
    let mut current_locale = Value::Null;
    let fallback_locale = this
        .get("translationLocaleProvider")?
        .call("getDefaultLocaleCode", &[])?;
    translatable_entity.call("setFallbackLocale", &[&fallback_locale])?;
    if this
        .get("commandBasedChecker")?
        .call("isExecutedFromCLI", &[])?
        .is_truthy()
    {
        translatable_entity.call("setCurrentLocale", &[&fallback_locale])?;
        return Ok(Value::Null);
    }
    match php::attempt(|| {
        current_locale = this.get("localeContext")?.call("getLocaleCode", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Locale\Context\LocaleNotFoundException"],
            ) =>
        {
            current_locale = fallback_locale;
        }
        Err(thrown) => return Err(thrown),
    }
    translatable_entity.call("setCurrentLocale", &[&current_locale])?;
    Ok(Value::Null)
}
