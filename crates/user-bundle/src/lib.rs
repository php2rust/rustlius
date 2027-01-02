//! Port of sylius/user-bundle: the accounts of customers and administrators.
//!
//! Upstream: sylius/user-bundle

pub mod authentication;
mod configuration;
mod constants;
pub mod controller;
pub mod doctrine;
pub mod event;
pub mod event_listener;
pub mod exception;
pub mod form;
pub mod mailer;
pub mod provider;
pub mod reloader;
mod users;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

const ALIAS: &str = "sylius_user";

/// The bundle of sylius/user-bundle.
#[derive(Debug)]
pub struct SyliusUserBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusUserBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\UserBundle\\SyliusUserBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\UserBundle\\DependencyInjection\\SyliusUserExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/UserBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        controller::declare();
        reloader::declare();
        provider::declare();
        mailer::declare();
        exception::declare();
        form::declare();
        event::declare();
        authentication::declare();
        event_listener::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\User\\Model")?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services/integrations/doctrine/orm")?;
        let users = config::array(config, "resources");
        services
            .container()
            .set_parameter("sylius.user.users", users.clone())?;
        register_resources(
            ALIAS,
            "sylius",
            config,
            &resolve_resources(&users),
            &mut services.container(),
        )?;
        services.load("services")?;
        users::add_parameters(&users, &mut services.container())?;
        users::add_services(&users, &mut services.container())?;
        Ok(())
    }
}

/// A resource for each subject and each of its parts, such as
/// `shop_user`; the parameter `sylius.user.users` has the subjects.
fn resolve_resources(subjects: &PhpArray) -> PhpArray {
    let mut resolved = PhpArray::new();
    for (subject, parts) in subjects {
        for (part, resource) in parts.as_array().into_iter().flatten() {
            if resource.as_array().is_some() {
                let name = format!("{}_{}", config::key(subject), config::key(part));
                resolved.insert(name.as_str(), resource.clone());
            }
        }
    }
    resolved
}
