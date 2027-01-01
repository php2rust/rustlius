//! The loader that leaves out routes of the API.
//!
//! Upstream: sylius/api-bundle ApiPlatform/Routing/ApiLoader.php

use std::sync::Arc;

use package_bundle::service::{add_class, argument, text, typed_argument};
use php2rs_compatibility_tools::value::Value;
use symfony_config::Error;
use symfony_config::loader::{LoaderInterface, LoaderObject, LoaderResolverInterface};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_routing::route_collection::RouteCollectionObject;

const CLASS: &str = r"Sylius\Bundle\ApiBundle\ApiPlatform\Routing\ApiLoader";
const LOADER: &str = r"Symfony\Component\Config\Loader\LoaderInterface";

/// `Sylius\Bundle\ApiBundle\ApiPlatform\Routing\ApiLoader`.
struct ApiLoader {
    base: Arc<dyn LoaderInterface>,
    operations_to_remove: Vec<String>,
}

impl LoaderInterface for ApiLoader {
    fn class(&self) -> &str {
        CLASS
    }

    fn load(&self, resource: &Value, r#type: Option<&[u8]>) -> Result<Value, Error> {
        let routes = self.base.load(resource, r#type)?;
        if let Some(routes) = RouteCollectionObject::of(&routes) {
            let names = self.operations_to_remove.iter().map(String::as_bytes);
            routes.lock().remove_all(&names.collect::<Vec<_>>());
        }
        Ok(routes)
    }

    fn supports(&self, resource: &Value, r#type: Option<&[u8]>) -> bool {
        self.base.supports(resource, r#type)
    }

    fn get_resolver(&self) -> Result<Arc<dyn LoaderResolverInterface>, Error> {
        self.base.get_resolver()
    }

    fn set_resolver(&self, resolver: Arc<dyn LoaderResolverInterface>) {
        self.base.set_resolver(resolver);
    }
}

/// Gives the class of the loader its constructor.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[LOADER], |arguments| {
        let base = typed_argument(
            arguments,
            CLASS,
            (0, "baseApiLoader"),
            LOADER,
            LoaderObject::of,
        )?;
        let names = match argument(arguments, 1, "operationsToRemove") {
            Value::Array(names) => names.values().map(text).collect(),
            _ => Vec::new(),
        };
        Ok(LoaderObject::value(Arc::new(ApiLoader {
            base,
            operations_to_remove: names,
        })))
    });
}
