//! The validation of classes that name their resource themselves.
//!
//! Upstream: api-platform/symfony Validator/Mapping/Loader/ResourceAwareLoader.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::PhpArray;
use symfony_dependency_injection::class_metadata::{ClassMetadata, ClassRegistry};
use symfony_validator::constraint::{ConstraintBase, Target, Targets};
use symfony_validator::dependency_injection::validator_services::LoaderObject;
use symfony_validator::mapping::class_metadata::ClassMetadata as Mapping;
use symfony_validator::mapping::loader::LoaderInterface;
use symfony_validator::{Error, constraint};

const LOADER: &str = r"ApiPlatform\Symfony\Validator\Mapping\Loader\ResourceAwareLoader";

/// `ResourceConstraint`.
#[derive(Clone, Debug, Default, PartialEq)]
struct ResourceConstraint {
    base: ConstraintBase,
}

impl ResourceConstraint {
    const CLASS: &'static str = r"ApiPlatform\Symfony\Validator\Constraints\ResourceConstraint";

    fn php_properties(&self) -> PhpArray {
        let mut properties = PhpArray::new();
        self.base.properties(&mut properties);
        properties
    }
}

constraint!(ResourceConstraint {
    fn get_targets(&self) -> Targets {
        Targets::One(Target::Class)
    }
});

/// `ResourceAwareLoader`.
struct ResourceAwareLoader;

impl LoaderInterface for ResourceAwareLoader {
    fn load_class_metadata(&self, metadata: &mut Mapping) -> Result<bool, Error> {
        if metadata.get_class_name() != r"ApiPlatform\Metadata\ResourceAwareInterface" {
            return Ok(false);
        }
        metadata.add_constraint(Arc::new(ResourceConstraint::default()))?;
        Ok(true)
    }
}

/// Gives the constructors of the classes to the container.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    let loader = ClassMetadata::class(LOADER)
        .with_constructor(|_| Ok(LoaderObject::value(LOADER, Arc::new(ResourceAwareLoader))));
    classes.add_implementation(loader);
}
