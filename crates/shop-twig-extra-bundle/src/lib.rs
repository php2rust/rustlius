//! Port of sylius/twig-extra: more Twig functions and filters, and
//! prefixes for the templates of components.
//!
//! Upstream: sylius/twig-extra

pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::validation::is_no_string;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::definition::builder::TreeBuilder;
use symfony_config::{Class, Error};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::exception::Result;

/// The bundle of sylius/twig-extra.
#[derive(Debug)]
pub struct SyliusTwigExtraBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

const PREFIXES: &str = "anonymous_component_template_prefixes";

impl Package for SyliusTwigExtraBundle {
    const CLASS: &'static str = "Sylius\\TwigExtra\\Symfony\\SyliusTwigExtraBundle";
    const EXTENSION: &'static str =
        "Sylius\\TwigExtra\\Symfony\\DependencyInjection\\SyliusTwigExtraExtension";
    const PATH: &'static str = "sylius/twig-extra/src/Symfony";
    const ROOT: &'static str = "sylius/twig-extra";
    const CONFIG: &'static str = "config";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        twig::declare();
    }

    fn configuration() -> std::result::Result<TreeBuilder, Error> {
        let tree = TreeBuilder::new("sylius_twig_extra")?;
        let prefixes = tree
            .get_root_node()
            .children()
            .array_node("twig_ux", None)?
            .children()
            .array_node(PREFIXES, None)?
            .use_attribute_as_key("prefix_name", true);
        prefixes.validate().always_then(only_strings).end()?;
        prefixes.scalar_prototype()?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        let prefixes = config::array(&config::array(config, "twig_ux"), PREFIXES);
        services
            .container()
            .set_parameter(&format!("sylius_twig_extra.twig_ux.{PREFIXES}"), prefixes)
    }
}

/// Each path must be a text.
fn only_strings(paths: Value) -> std::result::Result<Value, Error> {
    let wrong = paths
        .as_array()
        .and_then(|paths| paths.values().find(|path| is_no_string(path)));
    match wrong {
        Some(path) => Err(Error::new(
            Class::InvalidArgument,
            format!("Path must be a string. \"{}\" given.", path.debug_type()),
        )),
        None => Ok(paths),
    }
}
