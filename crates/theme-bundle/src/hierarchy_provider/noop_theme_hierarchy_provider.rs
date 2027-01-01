//! `NoopThemeHierarchyProvider`.
//!
//! Upstream: sylius/theme-bundle/src/HierarchyProvider/NoopThemeHierarchyProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\HierarchyProvider\NoopThemeHierarchyProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\HierarchyProvider\ThemeHierarchyProviderInterface",
        ])
        .import(&[r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface"])
        .method(
            "getThemeHierarchy(ThemeInterface $theme): array",
            get_theme_hierarchy,
        )
        .register();
}

/// `getThemeHierarchy()`.
fn get_theme_hierarchy(_: &Value, args: &[Value]) -> Outcome {
    let theme = &args[0];
    Ok(Value::from(php_array![theme.clone()]))
}
