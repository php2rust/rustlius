//! `AssetsProvider`.
//!
//! Upstream: sylius/theme-bundle/src/Asset/Installer/AssetsProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Asset\Installer\AssetsProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Asset\Installer\AssetsProviderInterface"])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\HierarchyProvider\ThemeHierarchyProviderInterface",
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
            r"Symfony\Component\HttpKernel\Bundle\BundleInterface",
            r"Symfony\Component\HttpKernel\KernelInterface",
        ])
        .property("private KernelInterface $kernel")
        .property("private ThemeHierarchyProviderInterface $themeHierarchyProvider")
        .method(
            "__construct(\
                 KernelInterface $kernel, ThemeHierarchyProviderInterface \
                 $themeHierarchyProvider)",
            constructor,
        )
        .method(
            "provideDirectoriesForTheme(ThemeInterface $rootTheme): iterable",
            provide_directories_for_theme,
        )
        .method(
            "provideDirectoriesForBundle(BundleInterface $bundle): iterable",
            provide_directories_for_bundle,
        )
        .method(
            "private getPublicBundleName(BundleInterface $bundle): string",
            get_public_bundle_name,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let kernel = &args[0];
    let theme_hierarchy_provider = &args[1];
    this.set("kernel", kernel.clone())?;
    this.set("themeHierarchyProvider", theme_hierarchy_provider.clone())?;
    Ok(Value::Null)
}

/// `provideDirectoriesForTheme()`.
fn provide_directories_for_theme(this: &Value, args: &[Value]) -> Outcome {
    let root_theme = &args[0];
    let mut yielded = Value::from(PhpArray::new());
    for (_, bundle) in this.get("kernel")?.call("getBundles", &[])?.pairs()? {
        for (_, yielded_value) in this
            .call("provideDirectoriesForBundle", &[&bundle])?
            .pairs()?
        {
            php::assign(&mut yielded, &[None], yielded_value.clone())?;
        }
    }
    let themes = php::array_reverse(&[&this
        .get("themeHierarchyProvider")?
        .call("getThemeHierarchy", &[root_theme])?])?;
    for (_, theme) in themes.pairs()? {
        php::assign(
            &mut yielded,
            &[Some(php::concat(&[
                &theme.call("getPath", &[])?,
                &Value::from("/public"),
            ])?)],
            "/".into(),
        )?;
    }
    Ok(yielded)
}

/// `provideDirectoriesForBundle()`.
fn provide_directories_for_bundle(this: &Value, args: &[Value]) -> Outcome {
    let bundle = &args[0];
    let mut yielded = Value::from(PhpArray::new());
    php::assign(
        &mut yielded,
        &[Some(php::concat(&[
            &bundle.call("getPath", &[])?,
            &Value::from("/Resources/public"),
        ])?)],
        php::concat(&[
            &Value::from("/bundles/"),
            &this.call("getPublicBundleName", &[bundle])?,
        ])?,
    )?;
    php::assign(
        &mut yielded,
        &[Some(php::concat(&[
            &bundle.call("getPath", &[])?,
            &Value::from("/public"),
        ])?)],
        php::concat(&[
            &Value::from("/bundles/"),
            &this.call("getPublicBundleName", &[bundle])?,
        ])?,
    )?;
    Ok(yielded)
}

/// `getPublicBundleName()`.
fn get_public_bundle_name(_: &Value, args: &[Value]) -> Outcome {
    let bundle = &args[0];
    php::strval(&php::preg_replace(&[
        &Value::from("/bundle$/"),
        &Value::from(""),
        &php::strtolower(&[&bundle.call("getName", &[])?])?,
    ])?)
}
