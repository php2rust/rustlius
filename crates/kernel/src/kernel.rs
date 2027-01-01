//! `App\Kernel`, a `MicroKernelTrait` kernel.
//!
//! Upstream: src/Kernel.php

use std::sync::Arc;

use package_bundle::pass::add_passes;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::kernel::{
    BundleClasses, BundleInterface, SERVICES_BUNDLE, ServicesBundle,
};
use symfony_dependency_injection::loader::{ConfigCallable, IgnoreErrors, PhpFile, PhpFileLoader};
use symfony_framework_bundle::FrameworkBundle;
use symfony_framework_bundle::dependency_injection::configuration::Platform;
use symfony_framework_bundle::kernel::{MicroAppKernel, MicroKernelSubclass};

use crate::bundles::{StandIn, ported};
use crate::classes::{Install, RecordedBundle};

/// Changes each bundle before the kernel gets it.
pub type Decorator =
    Arc<dyn Fn(Arc<dyn BundleInterface>) -> Arc<dyn BundleInterface> + Send + Sync>;

/// PHP files that do nothing in this install: an option for PHP before
/// 8.4, and configuration for bundles that are not installed.
const NO_OP_FILES: [&str; 2] = [
    "config/packages/doctrine_native_lazy_objects.php",
    "src/Sylius/Bundle/CoreBundle/Resources/config/app/winzou_state_machine.php",
];

/// `App\Kernel`.
pub struct ShopKernel {
    root: String,
    platform: Platform,
    bundles: Vec<RecordedBundle>,
    bundles_file: PhpArray,
    classes: Arc<ClassRegistry>,
    decorator: Decorator,
    has_api_listeners: bool,
}

/// Removes the listeners of the API, whose classes are not ported yet
/// (phase 7 in PLAN.md).
fn remove_api_listeners(container: &mut ContainerBuilder) -> Result<()> {
    for tag in ["kernel.event_listener", "kernel.event_subscriber"] {
        for id in container.find_tagged_service_ids(tag, false)?.keys() {
            let definition = container.get_definition(id)?;
            let is_api = definition.class().is_some_and(|class| {
                class.starts_with("ApiPlatform\\")
                    || class.starts_with("Sylius\\Bundle\\ApiBundle\\")
            });
            if is_api {
                definition.clear_tag(tag);
            }
        }
    }
    Ok(())
}

/// Registers the models, which the entity manager looks for by name.
fn declare_models() {
    orm_object::declare();
    symfony_objects::declare();
    shop_core::declare();
    currency::declare();
    inventory::declare();
    locale::declare();
    payum::declare();
    shop_payum_bundle::declare();
}

impl ShopKernel {
    /// The kernel of `install` in the project directory `root`.
    pub fn new(install: &Install, root: &str, decorator: Decorator) -> Self {
        declare_models();
        let bundles = install.bundles();
        // A bundle registers its PHP classes when it is made.
        for bundle in &bundles {
            drop(ported(&bundle.class, &install.platform()));
        }
        let classes = Arc::new(install.classes());
        php_class::service::use_container_classes(Arc::clone(&classes));
        Self {
            root: root.to_owned(),
            platform: install.platform(),
            bundles,
            bundles_file: install.bundles_file(),
            classes,
            decorator,
            has_api_listeners: true,
        }
    }

    /// The kernel without the listeners of the API.
    #[must_use]
    pub fn without_api_listeners(mut self) -> Self {
        self.has_api_listeners = false;
        self
    }

    /// The bundles of `config/bundles.php`: the other ones are those of
    /// the components, which `FrameworkBundle` requires.
    fn application_bundles(&self) -> impl Iterator<Item = &RecordedBundle> {
        self.bundles
            .iter()
            .filter(|bundle| !bundle.class.ends_with("\\BundleAdapter"))
    }

    /// The bundles that `FrameworkBundle` requires.
    fn component_bundles(&self) -> BundleClasses {
        let bundles = BundleClasses::new()
            .with(SERVICES_BUNDLE, Vec::new(), || {
                Arc::new(ServicesBundle::bundle())
            })
            .with(
                symfony_console_dependency_injection::CONSOLE_BUNDLE,
                symfony_console_dependency_injection::ConsoleBundle::required_bundles(),
                || Arc::new(symfony_console_dependency_injection::ConsoleBundle::bundle()),
            );
        let bundles = Arc::new(FrameworkBundle::installed_component_bundles(
            bundles,
            &self.classes,
        ));
        self.decorated(&bundles)
    }

    /// The `bundles`, each one changed by the decorator.
    fn decorated(&self, bundles: &Arc<BundleClasses>) -> BundleClasses {
        let mut decorated = BundleClasses::new();
        let mut pending: Vec<String> = FrameworkBundle::required_bundles()
            .into_iter()
            .map(|bundle| bundle.class)
            .collect();
        while let Some(class) = pending.pop() {
            if decorated.exists(&class) || !bundles.exists(&class) {
                continue;
            }
            let required = bundles.required(&class);
            pending.extend(required.iter().map(|bundle| bundle.class.clone()));
            // A class that exists can be made.
            let Ok(bundle) = bundles.instantiate(&class) else {
                continue;
            };
            let bundle = (self.decorator)(bundle);
            decorated = decorated.with(&class, required, move || Arc::clone(&bundle));
        }
        decorated
    }
}

impl MicroKernelSubclass for ShopKernel {
    fn class(&self) -> &'static str {
        "App\\Kernel"
    }

    fn file_name(&self) -> Option<String> {
        Some(format!("{}/src/Kernel.php", self.root))
    }

    fn build(
        &self,
        _kernel: &MicroAppKernel<Self>,
        container: &mut ContainerBuilder,
    ) -> Result<()> {
        if self.has_api_listeners {
            return Ok(());
        }
        add_passes(container, &[("RemoveApiListeners", remove_api_listeners)])
    }

    fn platform(&self) -> Platform {
        self.platform.clone()
    }

    fn get_project_dir(&self, _kernel: &MicroAppKernel<Self>) -> Result<String> {
        Ok(self.root.clone())
    }

    fn register_bundles(
        &self,
        _kernel: &MicroAppKernel<Self>,
    ) -> Result<Vec<Arc<dyn BundleInterface>>> {
        Ok(self
            .application_bundles()
            .map(|bundle| {
                (self.decorator)(
                    ported(&bundle.class, &self.platform)
                        .unwrap_or_else(|| Arc::new(StandIn(bundle.clone()))),
                )
            })
            .collect())
    }

    fn bundle_classes(&self) -> BundleClasses {
        self.component_bundles()
    }

    fn bundles_file(&self, _path: &str) -> Option<PhpArray> {
        Some(self.bundles_file.clone())
    }

    fn register_php_files(&self, loader: &PhpFileLoader) {
        for file in NO_OP_FILES {
            loader.register(
                &format!("{}/{file}", self.root),
                PhpFile::array(PhpArray::new),
            );
        }
        // `if (class_exists(SyliusAdminBundle::class))`: it is there.
        loader.register(
            &format!("{}/src/Sylius/Bundle/ShopBundle/Resources/config/app/integration/twig_hooks.php", self.root),
            PhpFile::callable(ConfigCallable::new(|arguments| {
                arguments.configurator.import(
                    "@SyliusShopBundle/Resources/config/app/integration/twig_hooks/sylius_admin/**/*.yaml",
                    None,
                    IgnoreErrors::Bool(false),
                    &Value::Null,
                )
            })),
        );
    }

    fn class_registry(&self) -> Option<Arc<ClassRegistry>> {
        Some(Arc::clone(&self.classes))
    }
}
