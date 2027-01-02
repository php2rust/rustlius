//! Port of sylius/channel-bundle: the channels (shops) of an installation.
//!
//! Upstream: sylius/channel-bundle

mod constants;
pub mod doctrine;
pub mod form;
mod resources;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use resource_bundle::compiler::add_to_composite;
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::{add_driver, add_resources_section};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_channel";

/// The bundle of sylius/channel-bundle.
#[derive(Debug)]
pub struct SyliusChannelBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusChannelBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\ChannelBundle\\SyliusChannelBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ChannelBundle\\DependencyInjection\\SyliusChannelExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/ChannelBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        form::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Channel\\Model")?;
        add_passes(
            container,
            &[
                (
                    "Sylius\\Bundle\\ChannelBundle\\DependencyInjection\\Compiler\\CompositeChannelContextPass",
                    register_contexts,
                ),
                (
                    "Sylius\\Bundle\\ChannelBundle\\DependencyInjection\\Compiler\\CompositeRequestResolverPass",
                    register_request_resolvers,
                ),
            ],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new(ALIAS)?;
        let root = tree.get_root_node().children();
        add_driver(&root)?;
        root.boolean_node("debug")?.default_null()?;
        add_resources_section(&root, &RESOURCES)?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services/integrations/doctrine/orm")?;
        register_resources(
            ALIAS,
            "sylius",
            config,
            &config::array(config, "resources"),
            &mut services.container(),
        )?;
        services.load("services")?;
        let debug = match config::get(config, "debug") {
            Value::Null => services.container().get_parameter("kernel.debug")?,
            debug => debug.clone(),
        };
        if debug.is_truthy() {
            services.load("services/integrations/debug")?;
            services
                .container()
                .get_definition("sylius.collector.channel")?
                .replace_argument(2, true)?;
        }
        services
            .container()
            .get_definition("sylius.repository.channel")?
            .set_lazy(true);
        autoconfigure(&mut services.container());
        Ok(())
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\ChannelBundle\\Attribute\\AsChannelContext",
        "sylius.context.channel",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\ChannelBundle\\Attribute\\AsRequestBasedChannelResolver",
        "sylius.context.channel.request_based.resolver",
        vec![TagValue::new("priority", 0, 0)],
    );
}

/// The services that find the channel, by priority.
fn register_contexts(container: &mut ContainerBuilder) -> Result<()> {
    add_to_composite(
        container,
        "sylius.context.channel",
        "sylius.context.channel.composite",
        "sylius.context.channel",
        "addContext",
    )
}

/// The services that find the channel of a request, by priority.
fn register_request_resolvers(container: &mut ContainerBuilder) -> Result<()> {
    add_to_composite(
        container,
        "sylius.context.channel.request_based.resolver",
        "sylius.context.channel.request_based.resolver.composite",
        "sylius.context.channel.request_based.resolver",
        "addResolver",
    )
}
