//! `TranslatorLoaderProvider`.
//!
//! Upstream: sylius/theme-bundle/src/Translation/Provider/Loader/TranslatorLoaderProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Translation\Provider\Loader\TranslatorLoaderProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\ThemeBundle\Translation\Provider\Loader\TranslatorLoaderProviderInterface"])
.property("private array $loaders")
.setter("__construct(array $loaders = [])", "loaders")
.getter("getLoaders(): array", "loaders")
.register();
}
