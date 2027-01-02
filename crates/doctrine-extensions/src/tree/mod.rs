//! `<gedmo:tree type="nested"/>`: the entities of a tree have a left and a
//! right number, so that one query reads a branch.
//!
//! Port of `Tree/TreeListener.php` with the strategy for nested sets. The
//! strategies with a closure table and with a path are not ported.
//!
//! Upstream: gedmo/doctrine-extensions src/Tree/TreeListener.php

mod changes;
mod hierarchy;
pub mod hydrator;
mod mapping;
mod nested;
mod repair;
pub(crate) mod repository;

use std::any::Any;
use std::sync::Arc;

use php_class::Outcome;
use php2rs_compatibility_tools::value::Thrown;
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::event::{
    LifecycleEventArgs, LoadClassMetadataEventArgs, ManagerEventArgs,
};

use self::mapping::CONFIGURATIONS;
pub use self::nested::Position;
use self::nested::Strategy;
use crate::entity::Entity;

/// The name of the class.
pub const CLASS: &str = r"Gedmo\Tree\TreeListener";

/// `TreeListener`.
#[derive(Default)]
pub struct TreeListener {
    strategy: Strategy,
}

/// Calls `body` with the strategy of the listener that the event manager of
/// `manager` has.
fn with_strategy<T>(
    manager: &Arc<dyn EntityManagerInterface>,
    body: impl FnOnce(&Strategy) -> Outcome<T>,
) -> Outcome<T> {
    for (_, listener) in manager.get_event_manager().get_listeners("onFlush") {
        // A listener that is a service stands for the real one.
        let listener = listener.target().unwrap_or(listener);
        let listener: &dyn Any = listener.as_ref();
        if let Some(listener) = listener.downcast_ref::<TreeListener>() {
            return body(listener.strategy());
        }
    }
    Err(Thrown::new(
        r"Gedmo\Exception\InvalidMappingException",
        "Tree listener was not found on your entity manager, it must be hooked into the event \
         manager",
        0,
    ))
}

impl TreeListener {
    /// The strategy of the trees.
    pub const fn strategy(&self) -> &Strategy {
        &self.strategy
    }

    /// `loadClassMetadata()`.
    ///
    /// # Errors
    ///
    /// The mapping of the entity is wrong.
    #[expect(clippy::unused_self, reason = "the signature of a method")]
    pub fn load_class_metadata(&self, args: &LoadClassMetadataEventArgs) -> Outcome<()> {
        CONFIGURATIONS
            .get(args.get_object_manager(), args.get_class_metadata())
            .map(drop)
    }

    /// `onFlush()`.
    ///
    /// # Errors
    ///
    /// Those of the entities and of the database.
    pub fn on_flush(&self, args: &ManagerEventArgs) -> Outcome<()> {
        let manager = args.get_object_manager();
        let unit = manager.get_unit_of_work();
        for object in unit.get_scheduled_entity_insertions() {
            let entity = Entity::new(manager, &object)?;
            if let Some(config) = CONFIGURATIONS.get(manager, &entity.class)? {
                Strategy::insert(&entity, &config)?;
                entity.recompute()?;
            }
        }
        for object in unit.get_scheduled_entity_updates() {
            let entity = Entity::new(manager, &object)?;
            if let Some(config) = CONFIGURATIONS.get(manager, &entity.class)? {
                self.strategy.update(&entity, &config)?;
            }
        }
        for object in unit.get_scheduled_entity_deletions() {
            let entity = Entity::new(manager, &object)?;
            if let Some(config) = CONFIGURATIONS.get(manager, &entity.class)? {
                Strategy::delete(&entity, &config)?;
            }
        }
        self.strategy.end_flush();
        Ok(())
    }

    /// `postPersist()`: a new entity has its identifier now, and gets its
    /// place.
    ///
    /// # Errors
    ///
    /// Those of the entities and of the database.
    pub fn post_persist(&self, args: &LifecycleEventArgs) -> Outcome<()> {
        let entity = Entity::new(args.get_object_manager(), args.get_object())?;
        match CONFIGURATIONS.get(entity.manager, &entity.class)? {
            Some(config) => self.strategy.place(&entity, &config),
            None => Ok(()),
        }
    }
}
