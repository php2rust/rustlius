//! `EmptyThemeContext`.
//!
//! Upstream: sylius/theme-bundle/src/Context/EmptyThemeContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Context\EmptyThemeContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Context\ThemeContextInterface"])
        .import(&[r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface"])
        .method("getTheme(): ?ThemeInterface", get_theme)
        .register();
}

/// `getTheme()`.
fn get_theme(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
