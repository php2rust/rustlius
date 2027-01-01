//! The repository factory of the entities that are resources without a
//! repository of their own.
//!
//! Upstream: sylius/resource-bundle src/Bundle/Doctrine/ORM/ContainerRepositoryFactory.php

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use doctrine_bundle::services::ServiceObject;
use package_bundle::service::{add_class, argument, text, typed_argument};
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::entity_repository::EntityRepository;
use php2rs_doctrine_orm::mapping::ClassMetadata;
use php2rs_doctrine_orm::repository::RepositoryFactory;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::Error;

const CLASS: &str = "Sylius\\Bundle\\ResourceBundle\\Doctrine\\ORM\\ContainerRepositoryFactory";
const FACTORY: &str = "Doctrine\\ORM\\Repository\\RepositoryFactory";
const REPOSITORY: &str = "Sylius\\Bundle\\ResourceBundle\\Doctrine\\ORM\\EntityRepository";

/// Gives the factory its constructor.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[FACTORY], |arguments| {
        let doctrine = typed_argument(
            arguments,
            CLASS,
            (0, "doctrineFactory"),
            FACTORY,
            ServiceObject::<dyn RepositoryFactory>::of,
        )?;
        let Value::Array(generic) = argument(arguments, 1, "genericEntities") else {
            return Err(Error::logic(
                "The argument $genericEntities is not an array.",
            ));
        };
        let factory: Arc<dyn RepositoryFactory> = Arc::new(ContainerRepositoryFactory {
            doctrine,
            generic: generic.values().map(text).collect(),
            managed: Mutex::default(),
        });
        Ok(ServiceObject::value(CLASS, &[FACTORY], factory))
    });
}

struct ContainerRepositoryFactory {
    doctrine: Arc<dyn RepositoryFactory>,
    /// The resources without a repository class.
    generic: HashSet<String>,
    /// The repositories by the name of the entity and the address of the
    /// entity manager.
    managed: Mutex<HashMap<(String, usize), Arc<EntityRepository>>>,
}

impl ContainerRepositoryFactory {
    fn get_or_create(
        &self,
        entity_manager: &Arc<dyn EntityManagerInterface>,
        metadata: Arc<ClassMetadata>,
    ) -> Arc<EntityRepository> {
        let address = Arc::as_ptr(entity_manager).cast::<()>().addr();
        let name = metadata.read().name.clone();
        let mut managed = self.managed.lock().unwrap_or_else(PoisonError::into_inner);
        let repository = managed.entry((name, address)).or_insert_with(|| {
            Arc::new(EntityRepository::with_class(
                entity_manager,
                Arc::clone(&metadata),
                REPOSITORY.to_owned(),
            ))
        });
        // The repository of a manager that is gone had another object.
        if repository.get_entity_manager().is_err() {
            *repository = Arc::new(EntityRepository::with_class(
                entity_manager,
                metadata,
                REPOSITORY.to_owned(),
            ));
        }
        Arc::clone(repository)
    }
}

impl RepositoryFactory for ContainerRepositoryFactory {
    fn get_repository(
        &self,
        entity_manager: &Arc<dyn EntityManagerInterface>,
        entity_name: &str,
    ) -> Result<Arc<EntityRepository>, Thrown> {
        let metadata = entity_manager.get_class_metadata(entity_name)?;
        let is_custom = metadata.read().custom_repository_class_name.is_some();
        if is_custom || !self.generic.contains(entity_name) {
            return self.doctrine.get_repository(entity_manager, entity_name);
        }
        Ok(self.get_or_create(entity_manager, metadata))
    }
}
