//! The extension of a package: PHP's `Extension` with the configuration
//! and the `load()` of the package.
//!
//! Upstream: none

use std::marker::PhantomData;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::definition::builder::TreeBuilder;
use symfony_config::{ConfigurationInterface, Error as ConfigError};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::extension::{Extension, ExtensionInterface};

use crate::Package;
use crate::files::{self, Services};

/// The `Configuration` of the package `P` for what the application wrote.
#[derive(Debug)]
pub struct PackageConfiguration<P> {
    configs: Vec<Value>,
    package: PhantomData<fn() -> P>,
}

impl<P: Package> PackageConfiguration<P> {
    /// The configuration for `configs`.
    pub fn new(configs: &[Value]) -> Self {
        Self {
            configs: configs.to_vec(),
            package: PhantomData,
        }
    }
}

impl<P: Package> ConfigurationInterface for PackageConfiguration<P> {
    fn get_config_tree_builder(&self) -> std::result::Result<TreeBuilder, ConfigError> {
        P::configuration_of(&self.configs)
    }
}

/// The extension of the package `P`.
#[derive(Debug)]
pub struct PackageExtension<P> {
    base: Extension,
    package: PhantomData<fn() -> P>,
}

impl<P: Package> Default for PackageExtension<P> {
    fn default() -> Self {
        Self::new()
    }
}

impl<P: Package> PackageExtension<P> {
    /// The extension.
    pub fn new() -> Self {
        Self {
            base: Extension::new(P::EXTENSION),
            package: PhantomData,
        }
    }

    /// `processConfiguration(new Configuration(), $configs)`.
    pub fn process(&self, configs: &[Value]) -> Result<PhpArray> {
        self.base
            .process_configuration(&PackageConfiguration::<P>::new(configs), configs)
    }
}

/// The service files of the package `P` for `container`.
fn services<P: Package>(container: &mut ContainerBuilder) -> Services<'_> {
    Services::new(container, format!("{}/{}", files::url(P::ROOT), P::CONFIG))
}

impl<P: Package> ExtensionInterface for PackageExtension<P> {
    fn class(&self) -> &str {
        P::EXTENSION
    }

    fn load(&self, configs: &[Value], container: &mut ContainerBuilder) -> Result<()> {
        let config = self.process(configs)?;
        P::load(&config, &services::<P>(container))
    }

    fn get_alias(&self) -> String {
        P::ALIAS.map_or_else(|| self.base.get_alias().unwrap_or_default(), str::to_owned)
    }

    fn prepend(&self, container: &mut ContainerBuilder) -> Option<Result<()>> {
        P::prepend(&services::<P>(container))
    }

    fn is_extension(&self) -> bool {
        true
    }

    fn get_processed_configs(&self) -> Option<Vec<PhpArray>> {
        Some(self.base.get_processed_configs())
    }

    fn get_configuration(
        &self,
        config: &[Value],
        _container: &ContainerBuilder,
    ) -> Option<Box<dyn ConfigurationInterface>> {
        Some(Box::new(PackageConfiguration::<P>::new(config)))
    }
}
