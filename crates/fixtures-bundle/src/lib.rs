//! Port of sylius/fixtures-bundle: suites of example data.
//!
//! Upstream: sylius/fixtures-bundle

mod configuration;

use include_dir::{Dir, include_dir};
use package_bundle::pass::{Process, add_passes};
use package_bundle::registry::reference;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

const FIXTURE_TAG: &str = "sylius_fixtures.fixture";
const LISTENER_TAG: &str = "sylius_fixtures.listener";

/// The service files for the database libraries.
const INTEGRATIONS: [(&str, &str); 3] = [
    ("doctrine", "orm"),
    ("doctrine_mongodb", "mongodb-odm"),
    ("doctrine_phpcr", "phpcr-odm"),
];

/// The bundle of sylius/fixtures-bundle.
#[derive(Debug)]
pub struct SyliusFixturesBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusFixturesBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\FixturesBundle\\SyliusFixturesBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\FixturesBundle\\DependencyInjection\\SyliusFixturesExtension";
    const PATH: &'static str = "sylius/fixtures-bundle/src";
    const FILES: &'static Dir<'static> = &FILES;

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        let fixtures: Process = |container| {
            register(
                container,
                "sylius_fixtures.fixture_registry",
                FIXTURE_TAG,
                "addFixture",
            )
        };
        let listeners: Process = |container| {
            register(
                container,
                "sylius_fixtures.listener_registry",
                LISTENER_TAG,
                "addListener",
            )
        };
        add_passes(
            container,
            &[
                (
                    "Sylius\\Bundle\\FixturesBundle\\DependencyInjection\\Compiler\\FixtureRegistryPass",
                    fixtures,
                ),
                (
                    "Sylius\\Bundle\\FixturesBundle\\DependencyInjection\\Compiler\\ListenerRegistryPass",
                    listeners,
                ),
            ],
        )
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        let mut container = services.container();
        let suites = container.find_definition("sylius_fixtures.suite_registry")?;
        for (name, suite) in &config::array(config, "suites") {
            suites.add_method_call(
                "addSuite",
                php_array![config::key(name), suite.clone()],
                false,
            )?;
        }
        for (interface, tag) in [
            (
                "Sylius\\Bundle\\FixturesBundle\\Fixture\\FixtureInterface",
                FIXTURE_TAG,
            ),
            (
                "Sylius\\Bundle\\FixturesBundle\\Listener\\ListenerInterface",
                LISTENER_TAG,
            ),
        ] {
            container
                .register_for_autoconfiguration(interface)
                .add_tag(tag, PhpArray::new());
        }
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        Some(load_integrations(services))
    }
}

fn load_integrations(services: &Services<'_>) -> Result<()> {
    for (extension, file) in INTEGRATIONS {
        if services.container().has_extension(extension) {
            services.load(&format!("services/integrations/doctrine/{file}"))?;
        }
    }
    Ok(())
}

/// `FixtureRegistryPass` and `ListenerRegistryPass`.
fn register(
    container: &mut ContainerBuilder,
    registry: &str,
    tag: &str,
    method: &str,
) -> Result<()> {
    if !container.has(registry) {
        return Ok(());
    }
    let registry = container.find_definition(registry)?;
    for (id, _) in container.find_tagged_service_ids(tag, false)?.iter() {
        registry.add_method_call(method, php_array![reference(id)], false)?;
    }
    Ok(())
}
