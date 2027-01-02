//! Port of babdev/pagerfanta-bundle: lists in pages.
//!
//! Upstream: babdev/pagerfanta-bundle

mod compiler;
pub mod cursor;
pub mod event_listener;
pub mod extension;
pub mod route_generator;
pub mod serializer;
pub mod twig;
pub mod view;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

const CUSTOM: &str = "custom";
const BAD_REQUEST: &str = "to_http_bad_request";
const NOT_FOUND: &str = "to_http_not_found";

/// The Twig templates of pagerfanta/twig.
const VIEWS: &str = "pagerfanta/pagerfanta/lib/Twig/templates";

/// A listener that gives an HTTP error for an error of a list.
struct ErrorListener {
    option: &'static str,
    strategy: &'static str,
    service: &'static str,
    class: &'static str,
}

const ERROR_LISTENERS: [ErrorListener; 3] = [
    ErrorListener {
        option: "out_of_range_page",
        strategy: NOT_FOUND,
        service: "pagerfanta.event_listener.convert_not_valid_max_per_page_to_not_found",
        class: "BabDev\\PagerfantaBundle\\EventListener\\ConvertNotValidMaxPerPageToNotFoundListener",
    },
    ErrorListener {
        option: "not_valid_current_page",
        strategy: NOT_FOUND,
        service: "pagerfanta.event_listener.convert_not_valid_current_page_to_not_found",
        class: "BabDev\\PagerfantaBundle\\EventListener\\ConvertNotValidCurrentPageToNotFoundListener",
    },
    ErrorListener {
        option: "invalid_cursor",
        strategy: BAD_REQUEST,
        service: "pagerfanta.event_listener.convert_invalid_cursor_to_bad_request",
        class: "BabDev\\PagerfantaBundle\\EventListener\\ConvertInvalidCursorToBadRequestListener",
    },
];

/// The bundle of babdev/pagerfanta-bundle.
#[derive(Debug)]
pub struct BabDevPagerfantaBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");
static VIEW_FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/pagerfanta-templates");

impl Package for BabDevPagerfantaBundle {
    const CLASS: &'static str = "BabDev\\PagerfantaBundle\\BabDevPagerfantaBundle";
    const EXTENSION: &'static str =
        "BabDev\\PagerfantaBundle\\DependencyInjection\\BabDevPagerfantaExtension";
    const PATH: &'static str = "babdev/pagerfanta-bundle";
    const CONFIG: &'static str = "config";
    const FILES: &'static Dir<'static> = &FILES;
    const OTHER_FILES: &'static [(&'static str, &'static Dir<'static>)] = &[(VIEWS, &VIEW_FILES)];
    const ALIAS: Option<&'static str> = Some("babdev_pagerfanta");

    fn declare() {
        serializer::declare();
        view::declare();
        twig::declare();
        route_generator::declare();
        event_listener::declare();
        cursor::declare();
        extension::declare();
        pagerfanta::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &compiler::PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new("babdev_pagerfanta")?;
        let root = tree.get_root_node().children();
        root.scalar_node("default_view")?.default_value("default")?;
        root.scalar_node("default_sequential_view")?
            .default_null()?;
        root.scalar_node("default_twig_template")?
            .default_value("@BabDevPagerfanta/default.html.twig")?;
        let strategies = root
            .array_node("exceptions_strategy", None)?
            .add_defaults_if_not_set()
            .children();
        for listener in &ERROR_LISTENERS {
            strategies
                .enum_node(listener.option)?
                .values(vec![Value::from(listener.strategy), Value::from(CUSTOM)])?
                .default_value(listener.strategy)?;
        }
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("pagerfanta")?;
        if services.has_bundle("TwigBundle")? {
            services.load("twig")?;
            let container = services.container();
            container
                .get_definition("pagerfanta.twig_runtime")?
                .replace_argument(0, config::get(config, "default_view").clone())?
                .replace_argument(3, config::get(config, "default_sequential_view").clone())?;
            container
                .get_definition("pagerfanta.view.twig")?
                .replace_argument(1, config::get(config, "default_twig_template").clone())?;
        }
        services.load("serializer")?;
        add_error_listeners(config, &mut services.container())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        let mut container = services.container();
        if container.has_extension("twig") {
            let path = format!("vendor://{VIEWS}/");
            container.prepend_extension_config(
                "twig",
                php_array!["paths" => php_array![path => "Pagerfanta"]],
            );
        }
        Some(Ok(()))
    }
}

fn add_error_listeners(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let strategies = config::array(config, "exceptions_strategy");
    for listener in &ERROR_LISTENERS {
        if config::string(config::get(&strategies, listener.option)) != listener.strategy {
            continue;
        }
        container
            .register(listener.service, Some(listener.class))?
            .add_tag(
                "kernel.event_listener",
                php_array![
                    "event" => "kernel.exception",
                    "method" => "onKernelException",
                    "priority" => 512,
                ],
            );
    }
    Ok(())
}
