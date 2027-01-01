//! The configuration `sylius_theme`.
//!
//! Upstream: sylius/theme-bundle src/DependencyInjection/Configuration.php
//! and the `buildConfiguration()` of the configuration sources

use php2rs_compatibility_tools::value::php_array;
use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_theme")?;
    let root = tree
        .get_root_node()
        .fix_xml_config("source", None)
        .children();
    let sources = root.array_node("sources", None)?.children();
    let files = sources
        .array_node("filesystem", None)?
        .can_be_enabled(None)?
        .fix_xml_config("directory", Some(b"directories"))
        .children();
    files
        .scalar_node("filename")?
        .default_value("composer.json")?
        .cannot_be_empty()?;
    files.scalar_node("scan_depth")?.default_value(1)?;
    files
        .array_node("directories", None)?
        .default_value(php_array!["%kernel.project_dir%/themes"])?
        .requires_at_least_one_element()
        .perform_no_deep_merging()
        .scalar_prototype()?;
    sources.array_node("test", None)?.can_be_enabled(None)?;
    for name in ["assets", "templating", "translations"] {
        root.array_node(name, None)?.can_be_disabled(None)?;
    }
    root.scalar_node("context")?
        .default_value("sylius.theme.context.settable")?
        .cannot_be_empty()?;
    root.boolean_node("legacy_mode")?
        .default_false()?
        .set_deprecated(
            "sylius/theme-bundle",
            "2.0",
            "\"%node%\" at path \"%path%\" is deprecated since Sylius/ThemeBundle 2.0 and will be removed in 3.0.",
        );
    Ok(tree)
}
