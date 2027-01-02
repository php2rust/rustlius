//! A bundle that a package gives to an application: its class, its files
//! (`resources/`, embedded in the program under `vendor://`) and its
//! extension.
//!
//! [`Package`] holds what differs between two bundles, as the classes
//! `AcmeBundle`, `AcmeExtension` and `Configuration` do in PHP.
//! [`PackageBundle::new`] makes the bundle for the kernel.
//!
//! Upstream: none

pub mod autoconfiguration;
pub mod extension;
pub mod files;
pub mod pass;
pub mod registry;
pub mod service;
pub mod validation;
pub mod value;

use std::any::TypeId;
use std::collections::BTreeSet;
use std::marker::PhantomData;
use std::sync::{Arc, Mutex, PoisonError};

use include_dir::Dir;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::extension::ExtensionInterface;
use symfony_http_kernel::bundle::{Bundle, BundleSubclass};

pub use crate::extension::PackageExtension;
pub use crate::files::Services;

/// What one package defines for its bundle.
pub trait Package: Send + Sync + 'static {
    /// The class of the bundle.
    const CLASS: &'static str;
    /// The class of its extension (`""` when it has none).
    const EXTENSION: &'static str;
    /// The directory of the bundle (`getPath()`) below `vendor/`.
    const PATH: &'static str;
    /// Where the service files are, below [`Self::ROOT`].
    const CONFIG: &'static str = "Resources/config";
    /// The files of the package, below [`Self::ROOT`].
    const FILES: &'static Dir<'static>;
    /// The directory of [`Self::FILES`] and of [`Self::CONFIG`], when the
    /// class of the bundle is deeper in the package.
    const ROOT: &'static str = Self::PATH;
    /// Files of other packages that the bundle gives: a directory below
    /// `vendor/` and its files.
    const OTHER_FILES: &'static [(&'static str, &'static Dir<'static>)] = &[];

    /// The alias of the extension, when it is not the one of its class.
    const ALIAS: Option<&'static str> = None;

    /// The address of the directory of the bundle.
    fn directory() -> String {
        files::url(Self::PATH)
    }

    /// Registers the PHP classes of the package, and those that it needs.
    fn declare() {}

    /// `Bundle::build()`.
    fn build(_container: &mut ContainerBuilder) -> Result<()> {
        Ok(())
    }

    /// `Configuration::getConfigTreeBuilder()`.
    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error>;

    /// `Extension::getConfiguration()`: [`Self::configuration`], when it
    /// does not depend on what the application wrote.
    fn configuration_of(
        _configs: &[Value],
    ) -> std::result::Result<TreeBuilder, symfony_config::Error> {
        Self::configuration()
    }

    /// `Extension::load()` with the processed configuration.
    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()>;

    /// `PrependExtensionInterface::prepend()`; `None` for an extension
    /// that does not have it.
    fn prepend(_services: &Services<'_>) -> Option<Result<()>> {
        None
    }
}

/// The packages whose classes and files the program has.
static DECLARED: Mutex<BTreeSet<TypeId>> = Mutex::new(BTreeSet::new());

/// Whether the program makes the bundle of `P` for the first time.
fn is_first<P: Package>() -> bool {
    DECLARED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(TypeId::of::<P>())
}

/// The bundle of the package `P`.
#[derive(Debug)]
pub struct PackageBundle<P>(PhantomData<fn() -> P>);

impl<P: Package> PackageBundle<P> {
    /// The bundle; its files are embedded in the program now.
    pub fn new() -> Bundle<Self> {
        // A kernel makes its bundles at each boot; PHP loads a class once.
        if is_first::<P>() {
            P::declare();
            files::embed(P::ROOT, P::FILES);
            for (path, files) in P::OTHER_FILES {
                files::embed(path, files);
            }
        }
        Bundle::new(P::CLASS, Self(PhantomData)).with_path(files::url(P::PATH))
    }
}

impl<P: Package> BundleSubclass for PackageBundle<P> {
    fn file_name(&self) -> String {
        let name = P::CLASS.rsplit('\\').next().unwrap_or(P::CLASS);
        format!("{}/{name}.php", files::url(P::PATH))
    }

    fn build(_bundle: &Bundle<Self>, container: &mut ContainerBuilder) -> Result<()> {
        P::build(container)
    }

    /// An extension with its own alias is not checked against the name of
    /// the bundle, as in a bundle that overrides this method.
    fn get_container_extension(
        bundle: &Bundle<Self>,
    ) -> Result<Option<Arc<dyn ExtensionInterface>>> {
        if P::ALIAS.is_some() {
            Self::create_container_extension(bundle)
        } else {
            bundle.parent_get_container_extension()
        }
    }

    fn create_container_extension(
        _bundle: &Bundle<Self>,
    ) -> Result<Option<Arc<dyn ExtensionInterface>>> {
        Ok((!P::EXTENSION.is_empty())
            .then(|| Arc::new(PackageExtension::<P>::new()) as Arc<dyn ExtensionInterface>))
    }
}
