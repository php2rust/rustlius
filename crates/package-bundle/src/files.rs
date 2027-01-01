//! The files of a package in the program, and the loader of its service
//! files.
//!
//! Upstream: none

use std::sync::Arc;

use include_dir::{Dir, DirEntry};
use php2rs_compatibility_tools::value::{Key, Value};
use symfony_config::FileLocator;
use symfony_config::loader::{LoaderInterface, LoaderResolver};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::extension::extension_trait::with_shared;
use symfony_dependency_injection::loader::{YamlFileLoader, from_config_error};
use symfony_finder::embedded;

/// The address of `path`, which is below `vendor/`.
pub(crate) fn url(path: &str) -> String {
    format!("{}://{path}", embedded::SCHEME)
}

/// Embeds the files of `dir` below `path`.
pub(crate) fn embed(path: &str, dir: &Dir<'_>) {
    for entry in dir.entries() {
        match entry {
            DirEntry::Dir(dir) => embed(path, dir),
            DirEntry::File(file) => {
                // `/` also on Windows.
                let name: Vec<_> = file
                    .path()
                    .iter()
                    .map(|part| part.to_string_lossy())
                    .collect();
                embedded::embed(&format!("{path}/{}", name.join("/")), file.contents());
            }
        }
    }
}

/// The container that an extension fills, and the service files of its
/// package.
#[derive(Debug)]
pub struct Services<'a> {
    container: std::cell::RefCell<&'a mut ContainerBuilder>,
    directory: String,
}

impl<'a> Services<'a> {
    /// The service files in `directory`.
    pub(crate) const fn new(container: &'a mut ContainerBuilder, directory: String) -> Self {
        Self {
            container: std::cell::RefCell::new(container),
            directory,
        }
    }

    /// The container.
    pub fn container(&self) -> std::cell::RefMut<'_, &'a mut ContainerBuilder> {
        self.container.borrow_mut()
    }

    /// The kernel has the bundle `name` (`kernel.bundles`).
    pub fn has_bundle(&self, name: &str) -> Result<bool> {
        let mut container = self.container.borrow_mut();
        if !container.has_parameter("kernel.bundles") {
            return Ok(false);
        }
        let bundles = container.get_parameter("kernel.bundles")?;
        Ok(bundles
            .as_array()
            .is_some_and(|bundles| bundles.get(&Key::from(name)).is_some()))
    }

    /// `$loader->load($file)`: a YAML file with the name of the PHP file
    /// of the package, without the extension.
    pub fn load(&self, file: &str) -> Result<()> {
        with_shared(&mut self.container.borrow_mut(), |shared| {
            let locator = Arc::new(FileLocator::new([self.directory.clone()]));
            let loader = YamlFileLoader::new(Arc::clone(shared), locator, None, false);
            // The loaders hold their resolver weakly.
            let _resolver = LoaderResolver::new(vec![loader.clone()]);
            loader
                .load(&Value::from(format!("{file}.yaml")), None)
                .map(drop)
                .map_err(|error| from_config_error(&error))
        })
    }
}
