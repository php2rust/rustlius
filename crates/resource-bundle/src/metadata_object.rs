//! `Sylius\Resource\Metadata\Metadata` as the PHP object that the registry
//! gives to the services of the shop.
//!
//! Upstream: sylius/resource-bundle src/Component/src/Metadata/Metadata.php

use std::sync::{Arc, PoisonError, RwLock};

use package_bundle::service::{Service, text};
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_doctrine_inflector::{Inflector, InflectorError, InflectorFactory};

use crate::metadata::Metadata;

const CLASS: &str = "Sylius\\Resource\\Metadata\\Metadata";
const INTERFACES: &[&str] = &["Sylius\\Resource\\Metadata\\MetadataInterface"];
const METHODS: &[&str] = &[
    "getAlias",
    "getApplicationName",
    "getName",
    "getHumanizedName",
    "getPluralName",
    "getDriver",
    "getStateMachineComponent",
    "getTemplatesNamespace",
    "getParameter",
    "hasParameter",
    "getParameters",
    "getClass",
    "hasClass",
    "getServiceId",
    "getPermissionCode",
];

/// The object of `metadata`.
pub fn metadata_value(metadata: Arc<Metadata>) -> Value {
    Service::new(CLASS, metadata)
        .implementing(INTERFACES)
        .with_methods(METHODS, |metadata, method, arguments| {
            call(metadata, method, arguments)
        })
        .into_value()
}

fn call(metadata: &Metadata, method: &str, arguments: &[Value]) -> Option<Result<Value, Thrown>> {
    let name = arguments.first().map_or_default(text);
    let parameter = |name: &str| metadata.parameter(name).cloned().unwrap_or_default();
    let method = METHODS
        .iter()
        .find(|known| known.eq_ignore_ascii_case(method))?;
    Some(Ok(match *method {
        "getAlias" => metadata.alias().into(),
        "getApplicationName" => metadata.application().into(),
        "getName" => metadata.name().into(),
        "getHumanizedName" => metadata.humanized_name().into(),
        "getPluralName" => return Some(plural(metadata.name())),
        "getDriver" => parameter("driver"),
        "getStateMachineComponent" => parameter("state_machine_component"),
        "getTemplatesNamespace" => parameter("templates"),
        "getParameter" => match metadata.parameter(&name) {
            Some(value) => value.clone(),
            None => return Some(Err(not_configured("Parameter", &name, metadata))),
        },
        "hasParameter" => metadata.parameter(&name).is_some().into(),
        "getParameters" => metadata.parameters().clone().into(),
        "getClass" => match metadata.class(&name) {
            Some(class) => class.into(),
            None => return Some(Err(not_configured("Class", &name, metadata))),
        },
        "hasClass" => metadata.class(&name).is_some().into(),
        "getServiceId" => metadata.service_id(&name).into(),
        _ => format!("{}.{name}", metadata.alias()).into(),
    }))
}

/// Makes the inflector that gives the plural names.
pub type InflectorBuilder = fn() -> Result<Inflector, InflectorError>;

static BUILDER: RwLock<InflectorBuilder> = RwLock::new(default_inflector);

/// `InflectorFactory::create()->build()`.
fn default_inflector() -> Result<Inflector, InflectorError> {
    InflectorFactory::create()?.build()
}

/// `Metadata::setInflector($inflector)`.
pub fn set_inflector(builder: InflectorBuilder) {
    *BUILDER.write().unwrap_or_else(PoisonError::into_inner) = builder;
}

/// `getPluralName()` of the resource `name`.
pub(crate) fn plural(name: &str) -> Result<Value, Thrown> {
    let builder = *BUILDER.read().unwrap_or_else(PoisonError::into_inner);
    let inflector =
        builder().map_err(|error| Thrown::new("InvalidArgumentException", error.to_string(), 0))?;
    Ok(inflector.pluralize(name.as_bytes()).into())
}

fn not_configured(what: &str, name: &str, metadata: &Metadata) -> Thrown {
    Thrown::new(
        "InvalidArgumentException",
        format!(
            "{what} \"{name}\" is not configured for resource \"{}\".",
            metadata.alias()
        ),
        0,
    )
}
