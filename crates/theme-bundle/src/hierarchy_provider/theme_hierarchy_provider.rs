//! `ThemeHierarchyProvider`.
//!
//! Upstream: sylius/theme-bundle/src/HierarchyProvider/ThemeHierarchyProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\HierarchyProvider\ThemeHierarchyProvider";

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
fn get_theme_hierarchy(this: &Value, args: &[Value]) -> Outcome {
    let theme = &args[0];
    let mut parents = Value::from(PhpArray::new());
    for (_, parent) in theme.call("getParents", &[])?.pairs()? {
        parents = php::array_merge(&[&parents, &this.call("getThemeHierarchy", &[&parent])?])?;
    }
    php::array_merge(&[&Value::from(php_array![theme.clone()]), &parents])
}
