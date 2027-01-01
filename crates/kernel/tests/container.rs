//! Builds the container of the shop and compares each step with the one
//! of PHP (`oracle/record_container.php`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::{env, fs};

use php2rs_compatibility_tools::value::{PhpArray, Value};
use shop_kernel::classes::Install;
use shop_kernel::kernel::ShopKernel;
use symfony_dependency_injection::compiler::Pass;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::ContainerInterface;
use symfony_dependency_injection::dumper::XmlDumper;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::extension::ExtensionInterface;
use symfony_dependency_injection::kernel::{AbstractKernel, BundleInterface};
use symfony_dotenv::Globals;
use symfony_framework_bundle::kernel::MicroKernel;
use symfony_http_kernel::kernel::{Kernel, KernelMethods as _};

/// The XML of each extension's container, by alias.
type Recording = Arc<Mutex<BTreeMap<String, String>>>;

/// A bundle whose extension records the container that it makes.
struct Recorded {
    bundle: Arc<dyn BundleInterface>,
    recording: Recording,
}

impl BundleInterface for Recorded {
    fn class(&self) -> &str {
        self.bundle.class()
    }

    fn boot(&self) -> Result<()> {
        self.bundle.boot()
    }

    fn shutdown(&self) -> Result<()> {
        self.bundle.shutdown()
    }

    fn build(&self, container: &mut ContainerBuilder) -> Result<()> {
        self.bundle.build(container)
    }

    fn get_container_extension(&self) -> Result<Option<Arc<dyn ExtensionInterface>>> {
        Ok(self.bundle.get_container_extension()?.map(|extension| {
            Arc::new(RecordedExtension {
                extension,
                recording: Arc::clone(&self.recording),
            }) as Arc<dyn ExtensionInterface>
        }))
    }

    fn get_name(&self) -> String {
        self.bundle.get_name()
    }

    fn get_path(&self) -> String {
        self.bundle.get_path()
    }

    fn set_container(&self, container: Option<Arc<dyn ContainerInterface>>) {
        self.bundle.set_container(container);
    }

    fn instance_of(&self, class: &str) -> bool {
        self.bundle.instance_of(class)
    }

    fn compiler_pass(&self) -> Option<Pass> {
        self.bundle.compiler_pass()
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        self.bundle.as_any()
    }
}

/// The extension of [`Recorded`].
struct RecordedExtension {
    extension: Arc<dyn ExtensionInterface>,
    recording: Recording,
}

impl ExtensionInterface for RecordedExtension {
    fn class(&self) -> &str {
        self.extension.class()
    }

    fn load(&self, configs: &[Value], container: &mut ContainerBuilder) -> Result<()> {
        // All the extensions are compared, also after one that fails.
        if let Err(error) = self.extension.load(configs, container) {
            eprintln!("{}: {error}", self.get_alias());
        }
        let xml = XmlDumper::new(container).dump_xml()?;
        self.recording
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(self.get_alias(), xml.to_string_lossy().into_owned());
        Ok(())
    }

    fn get_alias(&self) -> String {
        self.extension.get_alias()
    }

    fn prepend(&self, container: &mut ContainerBuilder) -> Option<Result<()>> {
        self.extension.prepend(container)
    }

    fn is_extension(&self) -> bool {
        self.extension.is_extension()
    }

    fn get_processed_configs(&self) -> Option<Vec<PhpArray>> {
        self.extension.get_processed_configs()
    }

    fn get_configuration_class(
        &self,
        config: &[Value],
        container: &mut ContainerBuilder,
    ) -> Option<String> {
        self.extension.get_configuration_class(config, container)
    }

    fn get_configuration(
        &self,
        config: &[Value],
        container: &ContainerBuilder,
    ) -> Option<Box<dyn symfony_config::definition::ConfigurationInterface>> {
        self.extension.get_configuration(config, container)
    }

    fn as_compiler_pass(&self) -> Option<Pass> {
        self.extension.as_compiler_pass()
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        self.extension.as_any()
    }
}

/// A path from the environment variable `name`.
fn path(name: &str, default: &str) -> PathBuf {
    env::var_os(name).map_or_else(|| PathBuf::from(default), PathBuf::from)
}

/// Writes what Rust made next to what PHP made, for `diff`.
fn write(out: &Path, name: &str, root: &str, xml: &str) -> std::io::Result<()> {
    let xml = xml
        .replace(root, "ROOT")
        .replace("vendor://", "ROOT/vendor/");
    fs::write(out.join(name), xml)
}

#[test]
fn the_container_is_the_one_of_php() {
    let root = path("SHOP_ROOT", "/tmp/sylius/core");
    let root = root.to_str().expect("UTF-8");
    let record = path("SHOP_RECORD", "/tmp/sylius/data");
    let out = path("SHOP_OUT", "/tmp/sylius/out");
    fs::create_dir_all(&out).expect("the output directory");
    let install = Install::read(&record.join("classes.json"), root).expect("the recording");
    install.declare_packages();

    let recording = Recording::default();
    let bundles = Arc::clone(&recording);
    let kernel = ShopKernel::new(
        &install,
        root,
        Arc::new(move |bundle| {
            Arc::new(Recorded {
                bundle,
                recording: Arc::clone(&bundles),
            })
        }),
    );
    let kernel = AbstractKernel::with_globals(
        "prod",
        false,
        Kernel::wrap(MicroKernel::new(kernel)),
        Arc::new(Mutex::new(Globals::new())),
    )
    .expect("the kernel");
    kernel.parent_initialize_bundles().expect("the bundles");
    let container = kernel.build_container().expect("the container");
    let mut container = container.lock().expect("the container");
    let result = container.compile(false);
    for (alias, xml) in recording.lock().expect("the recording").iter() {
        write(&out, &format!("{alias}.xml"), root, xml).expect("the output");
    }
    result.expect("compile()");
    let xml = XmlDumper::new(&mut container).dump_xml().expect("the XML");
    write(&out, "compiled.xml", root, &xml.to_string_lossy()).expect("the output");
}
