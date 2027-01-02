//! Port of payum/payum-bundle: the gateways of Payum, which takes
//! payments, and the storages of its models.
//!
//! The classes of the models are not checked in the configuration: it
//! does not know the classes of the application. `sonata_admin` is
//! refused, as in PHP.
//!
//! Upstream: payum/payum-bundle

pub mod action;
pub mod builder;
mod configuration;
pub mod container_aware_core_gateway_factory;
pub mod container_aware_registry;
pub mod controller;
pub mod event;
pub mod event_listener;
pub mod extension;
pub mod form;
mod pass;
pub mod payum_events;
pub mod reply;
mod reply_to_symfony_response_converter;
pub mod security;
mod storage;
pub mod traits;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::registry::reference;
use package_bundle::value::replace_recursive;
use package_bundle::{Package, Services, files};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};

const BUILDER: &str = "payum.builder";
const STATIC_REGISTRY: &str = "payum.static_registry";
const CONFIG_STORAGE: &str = "payum.dynamic_gateways.config_storage";
const CYPHER: &str = "payum.dynamic_gateways.cypher";
/// The directory of payum/core below `vendor/`.
const CORE: &str = "payum/core/Payum/Core";

/// The bundle of payum/payum-bundle.
#[derive(Debug)]
pub struct PayumBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");
static CORE_FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/payum-core");

impl Package for PayumBundle {
    const CLASS: &'static str = "Payum\\Bundle\\PayumBundle\\PayumBundle";
    const EXTENSION: &'static str =
        "Payum\\Bundle\\PayumBundle\\DependencyInjection\\PayumExtension";
    const PATH: &'static str = "payum/payum-bundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        payum::declare();
        symfony_objects::declare();
        payum_events::declare();
        container_aware_core_gateway_factory::declare();
        container_aware_registry::declare();
        event::declare();
        validator::declare();
        traits::declare();
        security::declare();
        form::declare();
        extension::declare();
        controller::declare();
        builder::declare();
        action::declare();
        reply::declare();
        event_listener::declare();
        reply_to_symfony_response_converter::declare();
    }
    const OTHER_FILES: &'static [(&'static str, &'static Dir<'static>)] = &[(CORE, &CORE_FILES)];

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(container, &pass::PASSES)
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        for file in ["payum", "commands", "controller", "form"] {
            services.load(file)?;
        }
        let debug = services.container().get_parameter("kernel.debug")?;
        if debug.is_truthy() {
            services.load("debug")?;
        }
        storage::add_all(&config::array(config, "storages"), services)?;
        let security = config::array(config, "security");
        for (class, storage) in &config::array(&security, "token_storage") {
            let id = storage::create(&config::key(class), storage, services)?;
            services
                .container()
                .set_definition("payum.security.token_storage", Definition::child(&id))?;
        }
        add_gateways(&services.container(), &config::array(config, "gateways"))?;
        if config::isset(config, "dynamic_gateways") {
            add_dynamic_gateways(&config::array(config, "dynamic_gateways"), services)?;
        }
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        Some(services.has_bundle("DoctrineBundle").map(|has_doctrine| {
            if has_doctrine {
                prepend_mapping(&mut services.container());
            }
        }))
    }
}

/// The gateways of the configuration; `core` has the options of each
/// gateway.
fn add_gateways(container: &ContainerBuilder, gateways: &PhpArray) -> Result<()> {
    let views = format!("{}/Resources/views", files::url(PayumBundle::PATH));
    let defaults = php_array![
        "payum.template.layout" => "@PayumCore\\layout.html.twig",
        "payum.template.obtain_credit_card" => "@PayumSymfonyBridge\\obtainCreditCard.html.twig",
        "payum.paths" => php_array!["PayumSymfonyBridge" => views],
        "payum.action.get_http_request" => reference("payum.action.get_http_request"),
        "payum.action.obtain_credit_card" => reference("payum.action.obtain_credit_card_builder"),
    ];
    let core = replace_recursive(&defaults, &config::array(gateways, "core"));
    let builder = container.get_definition(BUILDER)?;
    builder.add_method_call("addCoreGatewayFactoryConfig", php_array![core], false)?;
    for (name, gateway) in gateways {
        let name = config::key(name);
        if name != "core" {
            builder.add_method_call("addGateway", php_array![name, gateway.clone()], false)?;
        }
    }
    Ok(())
}

/// `loadDynamicGateways()`: gateways that the database has.
fn add_dynamic_gateways(gateways: &PhpArray, services: &Services<'_>) -> Result<()> {
    for (class, storage) in &config::array(gateways, "config_storage") {
        let id = storage::create(&config::key(class), storage, services)?;
        services
            .container()
            .set_definition(CONFIG_STORAGE, Definition::child(&id))?;
    }
    let mut container = services.container();
    let encryption = config::array(gateways, "encryption");
    if config::isset(&encryption, "defuse_secret_key") {
        let key = config::get(&encryption, "defuse_secret_key").clone();
        add_encryption(&mut container, key)?;
    }
    container
        .register(
            "payum.dynamic_registry",
            Some("Payum\\Core\\Registry\\DynamicRegistry"),
        )?
        .set_arguments(php_array![
            reference(CONFIG_STORAGE),
            reference(STATIC_REGISTRY)
        ])
        .set_public(true);
    if config::truthy(gateways, "sonata_admin") {
        return Err(Error::logic(
            "Not supported. Has to wait till Sonata Admin 4.x will be released.",
        ));
    }
    container.get_definition(BUILDER)?.add_method_call(
        "setGatewayConfigStorage",
        php_array![reference(CONFIG_STORAGE)],
        false,
    )?;
    Ok(())
}

/// The configuration of the gateways is encrypted in the database.
fn add_encryption(container: &mut ContainerBuilder, key: Value) -> Result<()> {
    container
        .register(
            CYPHER,
            Some("Payum\\Core\\Bridge\\Defuse\\Security\\DefuseCypher"),
        )?
        .add_argument(key);
    let id = "payum.dynamic_gateways.encrypted_config_storage";
    container
        .register(id, Some("Payum\\Core\\Storage\\CryptoStorageDecorator"))?
        .set_public(false)
        .set_decorated_service(Some(CONFIG_STORAGE), None, 0, InvalidBehavior::Exception)?
        .add_argument(reference(format!("{id}.inner")))
        .add_argument(reference(CYPHER));
    Ok(())
}

/// The entities of Payum, when the application has a database.
fn prepend_mapping(container: &mut ContainerBuilder) {
    let configs = container.get_extension_config("doctrine");
    let has = |section: &str| {
        configs
            .iter()
            .filter_map(Value::as_array)
            .rfind(|config| config.contains_key(&section.into()))
            .is_some_and(|config| config::truthy(config, section))
    };
    if !has("dbal") || !has("orm") {
        return;
    }
    let directory = format!("{}/Bridge/Doctrine/Resources/mapping", files::url(CORE));
    let mapping = php_array![
        "is_bundle" => false,
        "type" => "xml",
        "dir" => directory,
        "prefix" => "Payum\\Core\\Model",
    ];
    let orm = php_array!["mappings" => php_array!["payum" => mapping]];
    container.prepend_extension_config("doctrine", php_array!["orm" => orm]);
}
