//! The loader of the route type `sylius.resource`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Routing/ResourceLoader.php

use std::sync::{Arc, Weak};

use package_bundle::service::{Service, add_class, argument, string_argument, text};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::Processor;
use symfony_config::loader::{Loader, LoaderInterface, LoaderObject, LoaderResolverInterface};
use symfony_config::{Class, Error};
use symfony_dependency_injection::bundle_support::config::{
    array, get, isset, merge, opt_string, truthy,
};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_routing::loader::config_error;
use symfony_routing::route::{Arguments, Route};
use symfony_routing::route_collection::{RouteCollection, RouteCollectionObject};
use symfony_string::{AbstractString as _, UnicodeString};
use symfony_yaml::Flags;

use super::configuration::Configuration;
use crate::metadata::Metadata;
use crate::metadata_object::plural;
use crate::registry::Registry;

const CLASS: &str = "Sylius\\Bundle\\ResourceBundle\\Routing\\ResourceLoader";
const LOADER: &str = "Symfony\\Component\\Config\\Loader\\LoaderInterface";
const FACTORY: &str = "Sylius\\Bundle\\ResourceBundle\\Routing\\RouteFactory";
const FACTORY_INTERFACE: &str = "Sylius\\Bundle\\ResourceBundle\\Routing\\RouteFactoryInterface";
const PARSE_EXCEPTION: &str = "Symfony\\Component\\Yaml\\Exception\\ParseException";
const RESOURCE: &[u8] = b"sylius.resource";
const RESOURCE_API: &[u8] = b"sylius.resource_api";
const ACTIONS: [&str; 6] = ["show", "index", "create", "update", "delete", "bulkDelete"];

/// `Sylius\Bundle\ResourceBundle\Routing\ResourceLoader`.
///
/// The route factory of PHP only makes a `Route` and a `RouteCollection`,
/// so the loader makes them itself.
pub struct ResourceLoader {
    loader: Loader,
    registry: Arc<Registry>,
    /// `$routingPathBcLayer`: `null` counts as on, except for the path of
    /// the resource.
    with_old_paths: Option<bool>,
}

/// The pages of one resource.
#[expect(
    clippy::struct_excessive_bools,
    reason = "two settings that do not depend on each other, as in PHP"
)]
struct Pages<'a> {
    metadata: &'a Metadata,
    configuration: &'a PhpArray,
    is_api: bool,
    /// Whether the paths are those of the versions before 1.11.
    old_paths: bool,
}

/// The name, the path and the methods of a page.
struct Page {
    action: &'static str,
    name: &'static str,
    path: String,
    methods: &'static [&'static str],
}

impl ResourceLoader {
    /// `new ResourceLoader($resourceRegistry, $routeFactory, $env,
    /// $routingPathBcLayer)`.
    pub fn new(
        registry: Arc<Registry>,
        env: Option<&str>,
        with_old_paths: Option<bool>,
    ) -> Arc<Self> {
        Arc::new_cyclic(|this: &Weak<Self>| {
            let this: Weak<dyn LoaderInterface> = this.clone();
            Self {
                loader: Loader::new(env.map(str::as_bytes), this),
                registry,
                with_old_paths,
            }
        })
    }

    /// `load($resource, $type)`: the routes of the resource that the YAML
    /// text `resource` describes.
    ///
    /// # Errors
    ///
    /// Text that is not YAML, a wrong setting, or a resource that does not
    /// exist.
    pub fn routes(&self, resource: &Value, is_api: bool) -> Result<RouteCollection, Error> {
        let parsed = symfony_yaml::parse(text(resource).as_bytes(), Flags::default())
            .map_err(|error| exception(PARSE_EXCEPTION, &error.get_message().to_string_lossy()))?;
        let configuration =
            Processor.process_configuration(&Configuration, &php_array!["routing" => parsed])?;
        let actions = actions(&configuration)?;
        let alias = opt_string(&configuration, "alias").unwrap_or_default();
        let metadata = self
            .registry
            .get(&alias)
            .map_err(|thrown| exception(&thrown.class, &thrown.message.to_string_lossy()))?;
        let root = match opt_string(&configuration, "path") {
            Some(path) => path,
            None => self.root_path(&metadata)?,
        };
        let pages = Pages {
            metadata: &metadata,
            configuration: &configuration,
            is_api,
            old_paths: self.with_old_paths.unwrap_or(true),
        };
        let mut routes = RouteCollection::new();
        for page in pages.all(&root) {
            if actions.iter().any(|action| action == page.action) {
                let name = pages.route_name(page.name);
                routes.add(name, pages.route(page)?, 0);
            }
        }
        Ok(routes)
    }

    /// `getRootPath($pluralName)`. PHP calls behat/transliterator for the
    /// old paths; the names of the resources are ASCII words, for which it
    /// gives the same as `dashize()`.
    fn root_path(&self, metadata: &Metadata) -> Result<String, Error> {
        let plural = plural(metadata.name())
            .map_err(|thrown| exception(&thrown.class, &thrown.message.to_string_lossy()))?;
        let dashes = UnicodeString::new(&text(&plural))
            .snake()
            .map_err(|error| Error::new(Class::Logic, error.to_string()))?
            .into_string()
            .replace('_', "-");
        Ok(if self.with_old_paths == Some(true) {
            format!("/{dashes}")
        } else {
            dashes
        })
    }
}

impl LoaderInterface for ResourceLoader {
    fn class(&self) -> &str {
        CLASS
    }

    fn load(&self, resource: &Value, r#type: Option<&[u8]>) -> Result<Value, Error> {
        let routes = self.routes(resource, r#type == Some(RESOURCE_API))?;
        Ok(RouteCollectionObject::new(routes).to_value())
    }

    fn supports(&self, _resource: &Value, r#type: Option<&[u8]>) -> bool {
        r#type == Some(RESOURCE) || r#type == Some(RESOURCE_API)
    }

    fn get_resolver(&self) -> Result<Arc<dyn LoaderResolverInterface>, Error> {
        self.loader.get_resolver()
    }

    fn set_resolver(&self, resolver: Arc<dyn LoaderResolverInterface>) {
        self.loader.set_resolver(resolver);
    }
}

impl Pages<'_> {
    /// The pages in the order of their routes.
    fn all(&self, root: &str) -> Vec<Page> {
        let Self {
            is_api, old_paths, ..
        } = *self;
        let identifier = opt_string(self.configuration, "identifier").unwrap_or_default();
        let one = format!("{root}/{{{identifier}}}");
        let all = format!("{root}{}", if old_paths { "/" } else { "" });
        let (create, update) = if is_api {
            (all.clone(), one.clone())
        } else {
            (format!("{root}/new"), format!("{one}/edit"))
        };
        let (delete, bulk_delete) = if old_paths {
            (one.clone(), format!("{root}/bulk-delete"))
        } else {
            (format!("{one}/delete"), format!("{root}/bulk_delete"))
        };
        let delete = if is_api { one.clone() } else { delete };
        let page = |action, path, methods| Page {
            action,
            name: if action == "bulkDelete" {
                "bulk_delete"
            } else {
                action
            },
            path,
            methods,
        };
        let create_methods: &[&str] = if is_api { &["POST"] } else { &["GET", "POST"] };
        let update_methods: &[&str] = match (is_api, old_paths) {
            (true, _) => &["PUT", "PATCH"],
            (false, true) => &["GET", "PUT", "PATCH"],
            (false, false) => &["GET", "PUT", "PATCH", "POST"],
        };
        let delete_methods: &[&str] = if is_api || old_paths {
            &["DELETE"]
        } else {
            &["DELETE", "POST"]
        };
        let mut pages = vec![
            page("index", all, &["GET"]),
            page("create", create, create_methods),
            page("update", update, update_methods),
            page("show", one, &["GET"]),
        ];
        if !is_api {
            pages.push(page("bulkDelete", bulk_delete, delete_methods));
        }
        pages.push(page("delete", delete, delete_methods));
        pages
    }

    /// `createRoute(...)`.
    fn route(&self, page: Page) -> Result<Route, Error> {
        let controller = self.metadata.service_id("controller");
        let mut defaults = php_array![
            "_controller" => format!("{controller}::{}Action", page.action),
        ];
        let settings = self.settings(page.action);
        if !settings.is_empty() {
            defaults.insert("_sylius", settings.into());
        }
        let arguments = Arguments {
            defaults,
            methods: page.methods.iter().map(|&method| method.into()).collect(),
            condition: opt_string(self.configuration, "condition")
                .unwrap_or_default()
                .into(),
            ..Arguments::default()
        };
        Route::with(page.path, arguments).map_err(config_error)
    }

    /// The default `_sylius` of the page `action`, which the controller of
    /// the resource reads.
    fn settings(&self, action: &str) -> PhpArray {
        let configuration = self.configuration;
        let is_form = matches!(action, "create" | "update");
        let mut settings = PhpArray::new();
        if self.is_api {
            match action {
                "index" => {
                    settings.insert("serialization_groups", php_array!["Default"].into());
                }
                "delete" => {
                    settings.insert("csrf_protection", false.into());
                }
                _ => {
                    settings.insert(
                        "serialization_groups",
                        php_array!["Default", "Detailed"].into(),
                    );
                }
            }
        }
        let mut copy = |key: &str, is_wanted: bool| {
            if is_wanted {
                settings.insert(key, get(configuration, key).clone());
            }
        };
        copy("grid", action == "index" && isset(configuration, "grid"));
        copy("form", is_form && isset(configuration, "form"));
        for key in ["serialization_version", "section"] {
            copy(key, isset(configuration, key));
        }
        copy("criteria", truthy(configuration, "criteria"));
        copy(
            "filterable",
            configuration.get(&"filterable".into()).is_some(),
        );
        if let Some(templates) = opt_string(configuration, "templates")
            && (is_form || matches!(action, "show" | "index"))
        {
            let separator = if templates.contains(':') { ':' } else { '/' };
            let template = format!("{templates}{separator}{action}.html.twig");
            settings.insert("template", template.into());
        }
        if let Some(redirect) = opt_string(configuration, "redirect")
            && is_form
        {
            settings.insert("redirect", self.route_name(&redirect).into());
        }
        if isset(configuration, "permission") {
            settings.insert("permission", get(configuration, "permission").clone());
        }
        let vars = array(configuration, "vars");
        let for_all = array(&vars, "all");
        if isset(&vars, action) {
            settings.insert("vars", merge(&for_all, &array(&vars, action)).into());
        } else if isset(&vars, "all") {
            settings.insert("vars", for_all.into());
        }
        if action == "bulkDelete" {
            settings.insert("paginate", false.into());
            let arguments = php_array!["$ids"];
            let repository = php_array!["method" => "findById", "arguments" => arguments];
            settings.insert("repository", repository.into());
        }
        settings
    }

    /// `getRouteName($metadata, $configuration, $actionName)`.
    fn route_name(&self, action: &str) -> String {
        let section = opt_string(self.configuration, "section")
            .map_or_default(|section| format!("{section}_"));
        let (application, name) = (self.metadata.application(), self.metadata.name());
        format!("{application}_{section}{name}_{action}")
    }
}

/// The actions that get a route: all, those in `only`, or those that are
/// not in `except`.
fn actions(configuration: &PhpArray) -> Result<Vec<String>, Error> {
    let (only, except) = (array(configuration, "only"), array(configuration, "except"));
    let names = |list: &PhpArray| list.values().map(text).collect::<Vec<_>>();
    match (only.is_empty(), except.is_empty()) {
        (false, false) => Err(Error::new(
            Class::InvalidArgument,
            "You can configure only one of \"except\" & \"only\" options.",
        )),
        (false, true) => Ok(names(&only)),
        (true, _) => {
            let except = names(&except);
            let all = ACTIONS.map(str::to_owned).into_iter();
            Ok(all.filter(|action| !except.contains(action)).collect())
        }
    }
}

/// An error of another component.
fn exception(class: &str, message: &str) -> Error {
    let class = match class {
        "InvalidArgumentException" => Class::InvalidArgument,
        class => Class::Other {
            class: class.to_owned(),
            exception: true,
        },
    };
    Error::new(class, message)
}

/// Gives the classes of the loader their constructors.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, FACTORY, &[FACTORY_INTERFACE], |_| {
        Ok(Service::new(FACTORY, ())
            .implementing(&[FACTORY_INTERFACE])
            .into_value())
    });
    add_class(classes, CLASS, &[LOADER], |arguments| {
        let registry = Registry::argument(arguments, CLASS, (0, "resourceRegistry"))?;
        let env = string_argument(arguments, 2, "env");
        let with_old_paths = match argument(arguments, 3, "routingPathBcLayer") {
            Value::Null => None,
            value => Some(value.is_truthy()),
        };
        let loader = ResourceLoader::new(registry, env.as_deref(), with_old_paths);
        Ok(LoaderObject::value(loader))
    });
}
