//! Port of sylius/review-bundle: reviews of products and other subjects.
//!
//! Upstream: sylius/review-bundle

mod configuration;
pub mod doctrine;
pub mod event_listener;
pub mod form;
mod resources;
pub mod updater;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::registry::reference;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

const ALIAS: &str = "sylius_review";

/// The bundle of sylius/review-bundle.
#[derive(Debug)]
pub struct SyliusReviewBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusReviewBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\ReviewBundle\\SyliusReviewBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ReviewBundle\\DependencyInjection\\SyliusReviewExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/ReviewBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        form::declare();
        doctrine::declare();
        updater::declare();
        event_listener::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Review\\Model")?;
        add_passes(
            container,
            &[(
                "Sylius\\Bundle\\ReviewBundle\\DependencyInjection\\Compiler\\RegisterReviewFactoryPass",
                register_factories,
            )],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        let subjects = config::array(config, "resources");
        services
            .container()
            .set_parameter("sylius.review.subjects", subjects.clone())?;
        for subject in subjects.keys() {
            add_listeners(&config::key(subject), &mut services.container())?;
        }
        register_resources(
            ALIAS,
            "sylius",
            config,
            &resolve_resources(&subjects),
            &mut services.container(),
        )?;
        services.load("services")?;
        services.load("integrations/doctrine/orm")?;
        Ok(())
    }
}

/// A resource for each subject and each of its parts, such as
/// `product_review`; the parameter `sylius.review.subjects` has the subjects.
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

/// The service that calculates the average rating of `subject`, and the
/// listener that calls it when a review changes.
fn add_listeners(subject: &str, container: &mut ContainerBuilder) -> Result<()> {
    let updater = format!("sylius.updater.{subject}_review.average_rating");
    let definition = Definition::new(
        Some("Sylius\\Bundle\\ReviewBundle\\Updater\\AverageRatingUpdater"),
        php_array![
            reference("sylius.calculator.average_rating"),
            reference(format!("sylius.manager.{subject}_review")),
        ],
    );
    definition.set_public(true);
    container.set_definition(&updater, definition)?;

    let listener = Definition::new(
        Some("Sylius\\Bundle\\ReviewBundle\\EventListener\\ReviewChangeListener"),
        php_array![reference(updater)],
    );
    listener.set_public(true);
    for event in ["postPersist", "postUpdate", "preRemove"] {
        listener.add_tag(
            "doctrine.event_listener",
            php_array!["event" => event, "lazy" => true],
        );
    }
    container.set_definition(
        &format!("sylius.listener.{subject}_review_change"),
        listener,
    )?;
    Ok(())
}

/// The factory of each review also sets its subject.
fn register_factories(container: &mut ContainerBuilder) -> Result<()> {
    let subjects = container.get_parameter("sylius.review.subjects")?;
    for subject in subjects.as_array().into_iter().flat_map(PhpArray::keys) {
        let id = format!("sylius.factory.{}_review", config::key(subject));
        let decorated = Value::from(container.find_definition(&id)?);
        let factory = Definition::new(
            Some("Sylius\\Component\\Review\\Factory\\ReviewFactory"),
            php_array![decorated],
        );
        factory.set_public(true);
        container.set_definition(&id, factory)?;
    }
    Ok(())
}
