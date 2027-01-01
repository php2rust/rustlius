//! The loader of the route type `api_platform`.
//!
//! The metadata of the API is not ported yet (PLAN.md, phase 7): the
//! classes in `data/metadata_classes.txt`, which the loader needs, are
//! objects without methods, and the loader gives no routes. So the other
//! routes of an application work.
//!
//! Upstream: api-platform/symfony Routing/ApiLoader.php

use std::sync::{Arc, Weak};

use package_bundle::service::{Service, add_class};
use php2rs_compatibility_tools::value::Value;
use symfony_config::Error;
use symfony_config::loader::{Loader, LoaderInterface, LoaderObject, LoaderResolverInterface};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_routing::route_collection::{RouteCollection, RouteCollectionObject};

const CLASS: &str = r"ApiPlatform\Symfony\Routing\ApiLoader";
const LOADER: &str = r"Symfony\Component\Config\Loader\LoaderInterface";

/// `ApiPlatform\Symfony\Routing\ApiLoader`.
struct ApiLoader(Loader);

impl LoaderInterface for ApiLoader {
    fn class(&self) -> &str {
        CLASS
    }

    fn load(&self, _resource: &Value, _type: Option<&[u8]>) -> Result<Value, Error> {
        Ok(RouteCollectionObject::new(RouteCollection::new()).to_value())
    }

    fn supports(&self, _resource: &Value, r#type: Option<&[u8]>) -> bool {
        r#type == Some(b"api_platform")
    }

    fn get_resolver(&self) -> Result<Arc<dyn LoaderResolverInterface>, Error> {
        self.0.get_resolver()
    }

    fn set_resolver(&self, resolver: Arc<dyn LoaderResolverInterface>) {
        self.0.set_resolver(resolver);
    }
}

/// Gives the classes their constructors.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    for name in include_str!("../data/metadata_classes.txt").lines() {
        add_class(classes, name, &[], move |_| {
            Ok(Service::new(name, ()).into_value())
        });
    }
    add_class(classes, CLASS, &[LOADER], |_| {
        let loader = Arc::new_cyclic(|this: &Weak<ApiLoader>| {
            let this: Weak<dyn LoaderInterface> = this.clone();
            ApiLoader(Loader::new(None, this))
        });
        Ok(LoaderObject::value(loader))
    });
}
