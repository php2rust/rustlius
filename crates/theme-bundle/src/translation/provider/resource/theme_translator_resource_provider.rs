//! `ThemeTranslatorResourceProvider`.
//!
//! Upstream: sylius/theme-bundle/src/Translation/Provider/Resource/ThemeTranslatorResourceProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Translation\Provider\Resource\ThemeTranslatorResourceProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\ThemeBundle\Translation\Provider\Resource\TranslatorResourceProviderInterface"])
.import(&[r"Sylius\Bundle\ThemeBundle\HierarchyProvider\ThemeHierarchyProviderInterface", r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface", r"Sylius\Bundle\ThemeBundle\Repository\ThemeRepositoryInterface", r"Sylius\Bundle\ThemeBundle\Translation\Finder\TranslationFilesFinderInterface"])
.property("private TranslationFilesFinderInterface $translationFilesFinder")
.property("private ThemeRepositoryInterface $themeRepository")
.property("private ThemeHierarchyProviderInterface $themeHierarchyProvider")
.method("__construct(\
                 TranslationFilesFinderInterface $translationFilesFinder, \
                 ThemeRepositoryInterface $themeRepository, ThemeHierarchyProviderInterface \
                 $themeHierarchyProvider)", constructor)
.method("getResources(): array", get_resources)
.method("getResourcesLocales(): array", get_resources_locales)
.method("private extractResourcesFromTheme(ThemeInterface $mainTheme): array", extract_resources_from_theme)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let translation_files_finder = &args[0];
    let theme_repository = &args[1];
    let theme_hierarchy_provider = &args[2];
    this.set("translationFilesFinder", translation_files_finder.clone())?;
    this.set("themeRepository", theme_repository.clone())?;
    this.set("themeHierarchyProvider", theme_hierarchy_provider.clone())?;
    Ok(Value::Null)
}

/// `getResources()`.
fn get_resources(this: &Value, _: &[Value]) -> Outcome {
    let themes = this.get("themeRepository")?.call("findAll", &[])?;
    let mut resources = Value::from(PhpArray::new());
    for (_, theme) in themes.pairs()? {
        resources = php::array_merge(&[
            &resources,
            &this.call("extractResourcesFromTheme", &[&theme])?,
        ])?;
    }
    Ok(resources)
}

/// `getResourcesLocales()`.
fn get_resources_locales(this: &Value, _: &[Value]) -> Outcome {
    php::array_values(&[&php::array_unique(&[&php::array_map(&[
        &php::closure(move |args| {
            let translation_resource = &args[0];
            translation_resource.call("getLocale", &[])
        }),
        &this.call("getResources", &[])?,
    ])?])?])
}

/// `extractResourcesFromTheme()`.
fn extract_resources_from_theme(this: &Value, args: &[Value]) -> Outcome {
    let main_theme = &args[0];
    let themes = php::array_reverse(&[&this
        .get("themeHierarchyProvider")?
        .call("getThemeHierarchy", &[main_theme])?])?;
    let mut resources = Value::from(PhpArray::new());
    for (_, theme) in themes.pairs()? {
        let paths = this
            .get("translationFilesFinder")?
            .call("findTranslationFiles", &[&theme.call("getPath", &[])?])?;
        for (_, path) in paths.pairs()? {
            php::assign(
                &mut resources,
                &[None],
                construct(
                    r"Sylius\Bundle\ThemeBundle\Translation\Resource\ThemeTranslationResource",
                    &[main_theme, &path],
                )?,
            )?;
        }
    }
    Ok(resources)
}
