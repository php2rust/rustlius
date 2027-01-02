//! Port of knplabs/knp-menu-bundle: menus.
//!
//! Upstream: knplabs/knp-menu-bundle

mod compiler;
pub mod factory;
pub mod integration;
pub mod loader;
pub mod matcher;
mod menu_factory;
mod menu_item;
pub mod provider;
pub mod renderer;
pub mod twig;
pub mod util;

use std::sync::Arc;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::{attribute_argument, config};
use symfony_dependency_injection::class_metadata::{AttributeMetadata, Reflector};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

/// The Twig templates of knplabs/knp-menu.
const VIEWS: &str = "knplabs/knp-menu/src/Knp/Menu/Resources/views";

/// The bundle of knplabs/knp-menu-bundle.
#[derive(Debug)]
pub struct KnpMenuBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");
static VIEW_FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/menu-views");

impl Package for KnpMenuBundle {
    const CLASS: &'static str = "Knp\\Bundle\\MenuBundle\\KnpMenuBundle";
    const EXTENSION: &'static str =
        "Knp\\Bundle\\MenuBundle\\DependencyInjection\\KnpMenuExtension";
    const PATH: &'static str = "knplabs/knp-menu-bundle";
    const CONFIG: &'static str = "config";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        util::declare();
        renderer::declare();
        provider::declare();
        matcher::declare();
        menu_factory::declare();
        menu_item::declare();
        loader::declare();
        integration::declare();
        factory::declare();
        twig::declare();
    }
    const OTHER_FILES: &'static [(&'static str, &'static Dir<'static>)] = &[(VIEWS, &VIEW_FILES)];

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &compiler::PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new("knp_menu")?;
        let root = tree.get_root_node().children();
        root.array_node("providers", None)?
            .add_defaults_if_not_set()
            .children()
            .boolean_node("builder_alias")?
            .default_true()?;
        root.array_node("twig", None)?
            .add_defaults_if_not_set()
            .can_be_unset(true)
            .children()
            .scalar_node("template")?
            .default_value("@KnpMenu/menu.html.twig")?;
        root.boolean_node("route_voter")?.default_true()?;
        root.scalar_node("default_renderer")?
            .cannot_be_empty()?
            .default_value("twig")?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("menu")?;
        for (provider, enabled) in &config::array(config, "providers") {
            if enabled.is_truthy() {
                services
                    .container()
                    .get_definition(&format!("knp_menu.menu_provider.{}", config::key(provider)))?
                    .add_tag("knp_menu.provider", PhpArray::new());
            }
        }
        if config::isset(config, "twig") {
            services.load("twig")?;
            let template = config::get(&config::array(config, "twig"), "template").clone();
            services
                .container()
                .set_parameter("knp_menu.renderer.twig.template", template)?;
        }
        let mut container = services.container();
        if !config::truthy(config, "route_voter") {
            container.remove_definition("knp_menu.voter.router");
        }
        container.set_parameter(
            "knp_menu.default_renderer",
            config::get(config, "default_renderer").clone(),
        )?;
        for (interface, tag) in [
            (
                "Knp\\Menu\\Matcher\\Voter\\VoterInterface",
                "knp_menu.voter",
            ),
            (
                "Knp\\Menu\\Factory\\ExtensionInterface",
                "knp_menu.factory_extension",
            ),
        ] {
            container
                .register_for_autoconfiguration(interface)
                .add_tag(tag, PhpArray::new());
        }
        container.register_attribute_for_autoconfiguration(
            "Knp\\Bundle\\MenuBundle\\Attribute\\AsMenuBuilder",
            Arc::new(tag_menu_builder),
        );
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        let mut container = services.container();
        if container.has_extension("twig") {
            container.prepend_extension_config(
                "twig",
                php_array!["paths" => php_array![format!("vendor://{VIEWS}")]],
            );
        }
        Some(Ok(()))
    }
}

/// A method with `#[AsMenuBuilder]` makes the menu with its name.
#[expect(clippy::unnecessary_wraps, reason = "the signature of the callback")]
fn tag_menu_builder(
    definition: &Definition,
    attribute: &AttributeMetadata,
    reflector: &Reflector,
) -> Result<()> {
    if let Reflector::Method { method, .. } = reflector {
        let name = attribute_argument(&attribute.arguments, 0, "name")
            .cloned()
            .unwrap_or(Value::Null);
        definition.add_tag(
            "knp_menu.menu_builder",
            php_array!["alias" => name, "method" => method.name.clone()],
        );
    }
    Ok(())
}
