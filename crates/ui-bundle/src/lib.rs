//! Port of sylius/ui-bundle: components and icons of the pages.
//!
//! Upstream: sylius/ui-bundle

mod compiler;
pub mod controller;
pub mod form;
pub mod menu;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_pass;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{Key, PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::PassType;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// The bundle of sylius/ui-bundle.
#[derive(Debug)]
pub struct SyliusUiBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusUiBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\UiBundle\\SyliusUiBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\UiBundle\\DependencyInjection\\SyliusUiExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/UiBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        menu::declare();
        form::declare();
        controller::declare();
        twig::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        let before = PassType::BeforeOptimization;
        add_pass(
            container,
            "Sylius\\Bundle\\UiBundle\\DependencyInjection\\Compiler\\LiveComponentTagPass",
            compiler::tag_live_components,
            before,
            50,
        )?;
        add_pass(
            container,
            "Sylius\\Bundle\\UiBundle\\DependencyInjection\\Compiler\\TwigComponentTagPass",
            compiler::tag_twig_components,
            before,
            50,
        )?;
        add_pass(
            container,
            "Sylius\\Bundle\\UiBundle\\DependencyInjection\\Compiler\\UxIconsIconFinderPass",
            compiler::replace_icon_finder_environment,
            before,
            0,
        )
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new("sylius_ui")?;
        let root = tree.get_root_node().children();
        let twig_ux = root
            .array_node("twig_ux", None)?
            .add_defaults_if_not_set()
            .children();
        twig_ux
            .array_node("live_component_tags", None)?
            .use_attribute_as_key("name", true)
            .variable_prototype()?
            .validate()
            .if_true_with(|options| {
                options
                    .as_array().is_none_or(|options| options.get(&Key::from("route")).is_none())
            })
            .then_invalid("The \"route\" attribute is required for the child of \"sylius_ui.twig_ux.live_component_tags\".")
            .end()?;
        twig_ux
            .array_node("anonymous_component_template_prefixes", None)?
            .use_attribute_as_key("prefix_name", true)
            .scalar_prototype()?;
        twig_ux
            .scalar_node("component_default_template")?
            .cannot_be_empty()?
            .default_value("@SyliusUi/components/default.html.twig")?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        let twig_ux = config::array(config, "twig_ux");
        let mut container = services.container();
        for name in [
            "anonymous_component_template_prefixes",
            "live_component_tags",
        ] {
            container.set_parameter(
                &format!("sylius_ui.twig_ux.{name}"),
                config::array(&twig_ux, name),
            )?;
        }
        container.set_parameter(
            "sylius_ui.twig_ux.component_default_template",
            config::get(&twig_ux, "component_default_template").clone(),
        )
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        services
            .container()
            .prepend_extension_config("ux_icons", ux_icons());
        Some(Ok(()))
    }
}

/// `getUxIconsConfiguration()`.
fn ux_icons() -> PhpArray {
    // PHP gives the path from the directory of the extension's class.
    let icons = format!(
        "{}/DependencyInjection/../Resources/assets/icons",
        SyliusUiBundle::directory()
    );
    let set = |name: &str| Value::from(php_array!["path" => format!("{icons}/{name}")]);
    php_array![
        "icon_sets" => php_array!["tabler" => set("tabler"), "flagpack" => set("flagpack")],
        "iconify" => php_array!["enabled" => true],
        "default_icon_attributes" => php_array!["class" => "icon"],
        "ignore_not_found" => true,
    ]
}
