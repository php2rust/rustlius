//! `TranslatableInterface`.
//!
//! Upstream: sylius/resource src/Component/src/Model/TranslatableInterface.php

/// The name of the interface.
pub const INTERFACE: &str = r"Sylius\Resource\Model\TranslatableInterface";

/// Registers the interface. The validation files have a rule for its
/// translations.
pub fn declare() {
    php_class::interface(
        INTERFACE,
        &[
            r"getTranslations(): Doctrine\Common\Collections\Collection",
            r"getTranslation(?string $locale = null): Sylius\Resource\Model\TranslationInterface",
            r"hasTranslation(Sylius\Resource\Model\TranslationInterface $translation): bool",
            r"addTranslation(Sylius\Resource\Model\TranslationInterface $translation): void",
            r"removeTranslation(Sylius\Resource\Model\TranslationInterface $translation): void",
            "setCurrentLocale(string $locale): void",
            "setFallbackLocale(string $locale): void",
        ],
    );
}
