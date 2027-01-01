//! `SettableThemeContext`.
//!
//! Upstream: sylius/theme-bundle/src/Context/SettableThemeContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Context\SettableThemeContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Context\ThemeContextInterface"])
        .import(&[r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface"])
        .property("private ?ThemeInterface $theme = null")
        .setter("setTheme(ThemeInterface $theme): void", "theme")
        .getter("getTheme(): ?ThemeInterface", "theme")
        .register();
}
