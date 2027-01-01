//! The mapping driver that makes an entity of a mapped superclass which
//! is the model of a resource.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Doctrine/ResourceMappingDriverChain.php

use std::sync::Arc;

use package_bundle::service::{add_class, typed_argument};
use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_orm::mapping::ClassMetadata;
use php2rs_doctrine_persistence::mapping::ClassMetadata as PersistenceClassMetadata;
use php2rs_doctrine_persistence::mapping::driver::{
    MappingDriver, MappingDriverChain, MappingDriverObject,
};
use symfony_dependency_injection::class_metadata::ClassRegistry;

use crate::registry::Registry;

const CLASS: &str = "Sylius\\Bundle\\ResourceBundle\\Doctrine\\ResourceMappingDriverChain";
const DRIVER: &str = "Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver";

/// Gives the driver its constructor.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[DRIVER], |arguments| {
        let default = typed_argument(
            arguments,
            CLASS,
            (0, "mappingDriver"),
            DRIVER,
            MappingDriverObject::of,
        )?;
        let registry = Registry::argument(arguments, CLASS, (1, "resourceRegistry"))?;
        let chain = MappingDriverChain::new();
        chain.set_default_driver(default);
        let driver = Arc::new(ResourceMappingDriverChain { chain, registry });
        Ok(MappingDriverObject::value(CLASS, &[DRIVER], driver))
    });
}

struct ResourceMappingDriverChain {
    chain: MappingDriverChain,
    registry: Arc<Registry>,
}

impl ResourceMappingDriverChain {
    fn convert_mapped_superclass(&self, metadata: &ClassMetadata) {
        let mut metadata = metadata.write();
        if !metadata.is_mapped_superclass {
            return;
        }
        let model = self
            .registry
            .by_class(&metadata.name)
            .and_then(|resource| resource.class("model"));
        if model.as_ref() == Some(&metadata.name) {
            metadata.is_mapped_superclass = false;
        }
    }
}

impl MappingDriver for ResourceMappingDriverChain {
    fn load_metadata_for_class(
        &self,
        class_name: &str,
        metadata: &dyn PersistenceClassMetadata,
    ) -> Result<(), Thrown> {
        self.chain.load_metadata_for_class(class_name, metadata)?;
        if let Some(metadata) = metadata.downcast_ref::<ClassMetadata>() {
            self.convert_mapped_superclass(metadata);
        }
        Ok(())
    }

    fn get_all_class_names(&self) -> Result<Vec<String>, Thrown> {
        self.chain.get_all_class_names()
    }

    fn is_transient(&self, class_name: &str) -> Result<bool, Thrown> {
        self.chain.is_transient(class_name)
    }

    fn parent(&self) -> Option<&dyn MappingDriver> {
        Some(&self.chain)
    }
}
