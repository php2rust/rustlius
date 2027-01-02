//! `App\Kernel`, a `MicroKernelTrait` kernel.
//!
//! Upstream: src/Kernel.php

use std::sync::Arc;

use package_bundle::pass::add_pass;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::compiler::PassType;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::kernel::{
    BundleClasses, BundleInterface, SERVICES_BUNDLE, ServicesBundle,
};
use symfony_dependency_injection::loader::{ConfigCallable, IgnoreErrors, PhpFile, PhpFileLoader};
use symfony_framework_bundle::FrameworkBundle;
use symfony_framework_bundle::dependency_injection::configuration::Platform;
use symfony_framework_bundle::kernel::{MicroAppKernel, MicroKernelSubclass};
use symfony_http_kernel::kernel::KernelMethods as _;
use symfony_twig_bridge::service::EnvironmentObject;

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
    has_api: bool,
}

/// The tags through which the services of the shop pages get services of the
/// API.
const SHARED_TAGS: [&str; 10] = [
    "controller.argument_value_resolver",
    "kernel.cache_warmer",
    "kernel.event_listener",
    "kernel.event_subscriber",
    "property_info.list_extractor",
    "security.expression_language_provider",
    "security.voter",
    "serializer.encoder",
    "serializer.normalizer",
    "serializer.normalizer.default",
];

/// Takes the services of the API, whose classes are not ported yet (phase 7
/// in PLAN.md), out of the services of Symfony.
fn separate_api_services(container: &mut ContainerBuilder) -> Result<()> {
    for tag in SHARED_TAGS {
        for id in container.find_tagged_service_ids(tag, false)?.keys() {
            let definition = container.get_definition(id)?;
            if is_of_api(&definition.class().unwrap_or_else(|| (*id).to_owned())) {
                definition.clear_tag(tag);
            }
        }
    }
    Ok(())
}

fn is_of_api(class: &str) -> bool {
    class.starts_with("ApiPlatform\\") || class.starts_with("Sylius\\Bundle\\ApiBundle\\")
}

/// Takes the loaders that the API gives to the serializer out of its
/// services.
fn separate_api_loaders(container: &mut ContainerBuilder) -> Result<()> {
    for id in [
        "serializer.mapping.chain_loader",
        "serializer.mapping.cache_warmer",
    ] {
        if !container.has_definition(id) {
            continue;
        }
        let definition = container.get_definition(id)?;
        let Value::Array(loaders) = definition.argument(0)? else {
            continue;
        };
        let others = loaders.values().filter(|loader| {
            let class = Definition::from_value(loader).and_then(|loader| loader.class());
            !class.is_some_and(|class| is_of_api(&class))
        });
        definition.replace_argument(0, PhpArray::list(others.cloned()))?;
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
            has_api: true,
        }
    }

    /// The kernel whose pages do not use the services of the API.
    #[must_use]
    pub fn without_api(mut self) -> Self {
        self.has_api = false;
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

    /// Boots, and reads the templates when the program runs, as PHP does.
    fn boot(&self, kernel: &MicroAppKernel<Self>) -> Result<()> {
        kernel.parent_kernel_boot()?;
        let twig = kernel.container()?.get("twig", InvalidBehavior::Null)?;
        if let Some(twig) = twig.and_then(|twig| EnvironmentObject::of(&twig)) {
            twig.configure(|environment| environment.interpret_templates(true));
        }
        Ok(())
    }

    fn file_name(&self) -> Option<String> {
        Some(format!("{}/src/Kernel.php", self.root))
    }

    fn build(
        &self,
        _kernel: &MicroAppKernel<Self>,
        container: &mut ContainerBuilder,
    ) -> Result<()> {
        if self.has_api {
            return Ok(());
        }
        // before the passes that collect the services with these tags
        add_pass(
            container,
            "SeparateApiServices",
            separate_api_services,
            PassType::BeforeOptimization,
            50,
        )?;
        // after the passes of the API that add the loaders
        add_pass(
            container,
            "SeparateApiLoaders",
            separate_api_loaders,
            PassType::BeforeOptimization,
            -1000,
        )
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
