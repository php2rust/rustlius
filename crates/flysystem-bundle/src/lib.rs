//! Port of league/flysystem-bundle: the places where files are kept.
//! The adapters `local`, `lazy` and `memory` are ported, and a service of
//! the application can be an adapter.
//!
//! Upstream: league/flysystem-bundle

mod adapter;
mod configuration;
mod storage;

use include_dir::Dir;
use package_bundle::pass::add_passes;
use package_bundle::registry::{reference, tagged};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::argument::{IteratorArgument, ServiceLocatorArgument};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::ServiceLocatorTagPass;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// The tag of a storage.
const TAG: &str = "flysystem.storage";
const LAZY_FACTORY: &str = "flysystem.adapter.lazy.factory";

/// The bundle of league/flysystem-bundle.
#[derive(Debug)]
pub struct FlysystemBundle;

/// The package has no files that the program needs.
static FILES: Dir<'static> = Dir::new("", &[]);

impl Package for FlysystemBundle {
    const CLASS: &'static str = "League\\FlysystemBundle\\FlysystemBundle";
    const EXTENSION: &'static str =
        "League\\FlysystemBundle\\DependencyInjection\\FlysystemExtension";
    const PATH: &'static str = "league/flysystem-bundle/src";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        flysystem::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(
            container,
            &[(
                "League\\FlysystemBundle\\DependencyInjection\\Compiler\\LazyFactoryPass",
                fill_lazy_factory,
            )],
        )
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        let mut container = services.container();
        container
            .register(
                LAZY_FACTORY,
                Some("League\\FlysystemBundle\\Lazy\\LazyFactory"),
            )?
            .set_public(false);
        for command in ["PushCommand", "PullCommand"] {
            let class = format!("League\\FlysystemBundle\\Command\\{command}");
            let storages = IteratorArgument::tagged(TAG, Some("storage"), true, Vec::new(), true);
            container
                .register(&class, Some(&class))?
                .set_public(false)
                .set_argument(
                    "$storages",
                    ServiceLocatorArgument::from_tagged(storages).to_value(),
                )
                .add_tag("console.command", PhpArray::new());
        }
        for (name, storage) in &config::array(config, "storages") {
            let storage = storage.as_array().cloned().unwrap_or_default();
            storage::add(&mut container, &config::key(name), &storage)?;
        }
        Ok(())
    }
}

/// `LazyFactoryPass`.
fn fill_lazy_factory(container: &mut ContainerBuilder) -> Result<()> {
    let mut factories = PhpArray::new();
    for (id, attributes) in tagged(container, TAG)? {
        if let Some(storage) = config::opt_string(&attributes, "storage") {
            factories.insert(storage.as_str(), reference(id));
        }
    }
    let factories = ServiceLocatorTagPass::register(container, &factories, None)?;
    container
        .get_definition(LAZY_FACTORY)?
        .set_argument(0, factories);
    Ok(())
}

/// The tag of the storage `name`.
fn storage_tag(name: &str) -> PhpArray {
    php_array!["storage" => name]
}
