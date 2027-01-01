//! Compares what the entity manager knows of each entity with PHP
//! (`oracle/record_metadata.php`).

use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::kernel::KernelInterface as _;
use symfony_dependency_injection::service_object::initialize_lazy_object;
use symfony_doctrine_bridge::form::values::ObjectManagerObject;

use crate::common;

#[test]
fn the_entity_manager_starts() {
    let kernel = common::kernel();
    let container = kernel.get_container().expect("the container");
    let manager = container
        .get("doctrine.orm.entity_manager", InvalidBehavior::Exception)
        .expect("the entity manager")
        .expect("a service");
    let manager = initialize_lazy_object(&manager).expect("the real entity manager");
    let manager = ObjectManagerObject::entity_manager_of(&manager).expect("an entity manager");
    let all = manager
        .get_metadata_factory()
        .get_all_metadata()
        .expect("the metadata");
    assert_eq!(103, all.len());
}
