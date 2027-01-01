//! The XML mapping of the models of a bundle with resources.
//!
//! Upstream: sylius/resource-bundle src/Bundle/AbstractResourceBundle.php

use doctrine_bundle::dependency_injection::compiler::DoctrineOrmMappingsPass;
use package_bundle::Package;
use symfony_dependency_injection::compiler::{Pass, PassType};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::driver::DOCTRINE_ORM;

/// `AbstractResourceBundle::build()` of the bundle `P`, whose models are
/// in `namespace`. `prefix` is `getBundlePrefix()`, such as `sylius_order`.
pub fn add_mapping_pass<P: Package>(
    container: &mut ContainerBuilder,
    prefix: &str,
    namespace: &str,
) -> Result<()> {
    let directory = format!("{}/Resources/config/doctrine/model", P::directory());
    let pass = DoctrineOrmMappingsPass::create_xml_mapping_driver(
        &[(directory, namespace.to_owned())],
        vec![format!("{prefix}.object_manager")],
        Some(&format!("{prefix}.driver.{DOCTRINE_ORM}")),
        false,
    );
    container
        .add_compiler_pass(Pass::new(pass), PassType::BeforeOptimization, 0)
        .map(drop)
}
