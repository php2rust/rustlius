//! `HierarchicalTemplateLocator`.
//!
//! Upstream: sylius/theme-bundle/src/Twig/Locator/HierarchicalTemplateLocator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Twig\Locator\HierarchicalTemplateLocator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateLocatorInterface"])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\HierarchyProvider\ThemeHierarchyProviderInterface",
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
        ])
        .property("private TemplateLocatorInterface $templateLocator")
        .property("private ThemeHierarchyProviderInterface $themeHierarchyProvider")
        .method(
            "__construct(\
                 TemplateLocatorInterface $templateLocator, ThemeHierarchyProviderInterface \
                 $themeHierarchyProvider)",
            constructor,
        )
        .method(
            "locate(string $template, ThemeInterface $theme): string",
            locate,
        )
        .method("supports(string $template): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let template_locator = &args[0];
    let theme_hierarchy_provider = &args[1];
    this.set("templateLocator", template_locator.clone())?;
    this.set("themeHierarchyProvider", theme_hierarchy_provider.clone())?;
    Ok(Value::Null)
}

/// `locate()`.
fn locate(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let theme = &args[1];
    let provided_themes = this
        .get("themeHierarchyProvider")?
        .call("getThemeHierarchy", &[theme])?;
    for (_, provided_theme) in provided_themes.pairs()? {
        match php::attempt(|| {
            this.get("templateLocator")?
                .call("locate", &[template, &provided_theme])
        }) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    Err(php::exception(
        r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException",
        &[template, &provided_themes],
    )?)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    this.get("templateLocator")?.call("supports", &[template])
}
