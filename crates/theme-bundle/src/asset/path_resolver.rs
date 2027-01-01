//! `PathResolver`.
//!
//! Upstream: sylius/theme-bundle/src/Asset/PathResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Asset\PathResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Asset\PathResolverInterface"])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Asset\Installer\AssetsProviderInterface",
            r"Sylius\Bundle\ThemeBundle\Filesystem\FilesystemInterface",
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
        ])
        .property("private AssetsProviderInterface $assetsProvider")
        .property("private FilesystemInterface $filesystem")
        .method(
            "__construct(\
                 AssetsProviderInterface $assetsProvider, FilesystemInterface $filesystem)",
            constructor,
        )
        .method(
            "resolve(string $path, string $basePath, ThemeInterface $theme): string",
            resolve,
        )
        .method(
            "private shouldPathBeModified(string $relativePath, ThemeInterface $theme): bool",
            should_path_be_modified,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let assets_provider = &args[0];
    let filesystem = &args[1];
    this.set("assetsProvider", assets_provider.clone())?;
    this.set("filesystem", filesystem.clone())?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let mut base_path = args[1].clone();
    let theme = &args[2];
    let base_path_position_at_path;
    let base_path_length;
    base_path = php::rtrim(&[&base_path, &Value::from("/")])?;
    if same(&base_path, &Value::from(""))
        || same(&php::strpos(&[path, &base_path])?, &Value::from(false))
    {
        base_path_position_at_path = Value::from(0);
        base_path_length = Value::from(0);
    } else {
        base_path_position_at_path = php::intval(&php::strpos(&[path, &base_path])?);
        base_path_length = php::strlen(&[&base_path])?;
    }
    let relative_path = php::trim(&[
        &php::substr(&[
            path,
            &ops::add(&base_path_position_at_path, &base_path_length)?,
        ])?,
        &Value::from("/"),
    ])?;
    if this
        .call("shouldPathBeModified", &[&relative_path, theme])?
        .is_truthy()
    {
        let prefix_path = php::rtrim(&[
            &php::substr(&[path, &base_path_position_at_path, &base_path_length])?,
            &Value::from("/"),
        ])?;
        return php::sprintf(&[
            &Value::from("%s/_themes/%s/%s"),
            &prefix_path,
            &theme.call("getName", &[])?,
            &relative_path,
        ]);
    }
    Ok(path.clone())
}

/// `shouldPathBeModified()`.
fn should_path_be_modified(this: &Value, args: &[Value]) -> Outcome {
    let relative_path = &args[0];
    let theme = &args[1];
    for (origin_dir, mut target_dir) in this
        .get("assetsProvider")?
        .call("provideDirectoriesForTheme", &[theme])?
        .pairs()?
    {
        target_dir = php::trim(&[&target_dir, &Value::from("/")])?;
        if !same(&target_dir, &Value::from(""))
            && same(
                &php::strpos(&[relative_path, &target_dir])?,
                &Value::from(false),
            )
        {
            continue;
        }
        if !this
            .get("filesystem")?
            .call(
                "exists",
                &[&php::concat(&[
                    &origin_dir,
                    &Value::from("/"),
                    &php::ltrim(&[
                        &php::str_replace(&[&target_dir, &Value::from(""), relative_path])?,
                        &Value::from("/"),
                    ])?,
                ])?],
            )?
            .is_truthy()
        {
            continue;
        }
        return Ok(Value::from(true));
    }
    Ok(Value::from(false))
}
