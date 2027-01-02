//! Port of sylius/product-bundle: products, their variants, options and associations.
//!
//! Upstream: sylius/product-bundle

mod constants;
pub mod doctrine;
pub mod event_listener;
pub mod form;
mod resources;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::{Package, PackageExtension, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::resources_tree;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_product";

/// The bundle of sylius/product-bundle.
#[derive(Debug)]
pub struct SyliusProductBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusProductBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\ProductBundle\\SyliusProductBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ProductBundle\\DependencyInjection\\SyliusProductExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/ProductBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        form::declare();
        validator::declare();
        event_listener::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Product\\Model")?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        resources_tree(ALIAS, &RESOURCES)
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
        autoconfigure(&mut services.container());
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        Some(prepend_attribute(&mut services.container()))
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\ProductBundle\\Attribute\\AsProductVariantResolver",
        "sylius.product_variant_resolver",
        vec![TagValue::new("priority", 0, 0)],
    );
}

/// The classes of the attributes of a product, for the attribute bundle.
fn attribute_resource(subject: &Value) -> PhpArray {
    let attribute = php_array![
        "classes" => php_array![
            "model" => "Sylius\\Component\\Product\\Model\\ProductAttribute",
            "interface" => "Sylius\\Component\\Product\\Model\\ProductAttributeInterface",
            "controller" => "Sylius\\Bundle\\ResourceBundle\\Controller\\ResourceController",
            "repository" => "Sylius\\Bundle\\ProductBundle\\Doctrine\\ORM\\ProductAttributeRepository",
            "form" => "Sylius\\Bundle\\ProductBundle\\Form\\Type\\ProductAttributeType",
        ],
        "translation" => php_array!["classes" => php_array![
            "model" => "Sylius\\Component\\Product\\Model\\ProductAttributeTranslation",
            "interface" => "Sylius\\Component\\Product\\Model\\ProductAttributeTranslationInterface",
            "form" => "Sylius\\Bundle\\ProductBundle\\Form\\Type\\ProductAttributeTranslationType",
        ]],
    ];
    let value = php_array!["classes" => php_array![
        "model" => "Sylius\\Component\\Product\\Model\\ProductAttributeValue",
        "interface" => "Sylius\\Component\\Product\\Model\\ProductAttributeValueInterface",
        "repository" => "Sylius\\Bundle\\ProductBundle\\Doctrine\\ORM\\ProductAttributeValueRepository",
        "form" => "Sylius\\Bundle\\ProductBundle\\Form\\Type\\ProductAttributeValueType",
    ]];
    php_array!["subject" => subject.clone(), "attribute" => attribute, "attribute_value" => value]
}

/// The attribute bundle makes the attributes of a product.
fn prepend_attribute(container: &mut ContainerBuilder) -> Result<()> {
    let configs = container.get_extension_config(ALIAS);
    let config = PackageExtension::<SyliusProductBundle>::new().process(&configs)?;
    if container.has_extension("sylius_attribute") {
        let product = config::at(config::get(&config, "resources"), "product");
        let model = config::at(config::at(product, "classes"), "model");
        container.prepend_extension_config(
            "sylius_attribute",
            php_array!["resources" => php_array!["product" => attribute_resource(model)]],
        );
    }
    Ok(())
}
