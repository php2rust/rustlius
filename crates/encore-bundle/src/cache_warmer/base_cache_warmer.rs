//! `BaseCacheWarmer`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/CacheWarmer/BaseCacheWarmer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\CacheWarmer\BaseCacheWarmer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Symfony\Component\Cache\CacheWarmer\AbstractPhpFileCacheWarmer")
        .register();
}
