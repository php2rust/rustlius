//! `<gedmo:timestampable on="…"/>`: a field gets the time when the entity is
//! made, changed, or gets a value in another field.
//!
//! Port of `Timestampable/TimestampableListener.php`, its XML driver and its
//! event adapter, and of `AbstractTrackingListener.php`.
//!
//! Upstream: gedmo/doctrine-extensions src/AbstractTrackingListener.php

use std::sync::{Arc, Mutex, PoisonError};

use php_class::{Outcome, Php as _, construct, same};
use php2rs_compatibility_tools::date::object::date_of;
use php2rs_compatibility_tools::value::datetime::DateTime;
use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::event::{
    LifecycleEventArgs, LoadClassMetadataEventArgs, ManagerEventArgs,
};
use php2rs_doctrine_orm::exception::from_dbal;
use php2rs_doctrine_orm::mapping::ClassMetadataInfo;
use php2rs_doctrine_orm::mapping::driver::XmlElement;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_orm::unit_of_work::UnitOfWork;

use crate::entity::{Entity, change};
use crate::mapping::{Configurations, Mapping, fields, invalid};

/// The name of the class.
pub const CLASS: &str = r"Gedmo\Timestampable\TimestampableListener";

const TYPES: [&str; 11] = [
    "date",
    "date_immutable",
    "time",
    "time_immutable",
    "datetime",
    "datetime_immutable",
    "datetimetz",
    "datetimetz_immutable",
    "timestamp",
    "vardatetime",
    "integer",
];

/// The types that keep a `DateTimeImmutable`.
const IMMUTABLE_TYPES: [&str; 4] = [
    "date_immutable",
    "time_immutable",
    "datetime_immutable",
    "datetimetz_immutable",
];

static CONFIGURATIONS: Configurations<Timestamps> = Configurations::new();

/// The fields of an entity that get the time.
#[derive(Clone, Debug, Default, PartialEq)]
struct Timestamps {
    create: Vec<String>,
    update: Vec<String>,
    change: Vec<Tracked>,
}

/// A field that gets the time when `source` changes, or when it changes to
/// `value`.
#[derive(Clone, Debug, PartialEq)]
struct Tracked {
    field: String,
    source: String,
    value: Option<String>,
}

impl Mapping for Timestamps {
    fn read(&mut self, element: &XmlElement, class: &ClassMetadataInfo) -> Outcome<()> {
        let name = class.get_name();
        for (field, element) in fields(element, "timestampable") {
            if !TYPES.contains(&class.get_field_mapping(&field)?.r#type.as_str()) {
                return Err(invalid(format!(
                    "Field - [{field}] type is not valid and must be 'date', 'datetime' or \
                     'time' in class - {name}"
                )));
            }
            match element.attr("on") {
                Some("create") => self.create.push(field),
                Some("update") => self.update.push(field),
                Some("change") => {
                    let Some(tracked) = element.attr("field") else {
                        return Err(invalid(format!(
                            "Missing parameters on property - {field}, field must be set on \
                             [change] trigger in class - {name}"
                        )));
                    };
                    self.change.push(Tracked {
                        field,
                        source: tracked.to_owned(),
                        value: element.attr("value").map(str::to_owned),
                    });
                }
                _ => {
                    return Err(invalid(format!(
                        "Field - [{field}] trigger 'on' is not one of [update, create, change] \
                         in class - {name}"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// `TimestampableListener`.
#[derive(Default)]
pub struct TimestampableListener {
    clock: Mutex<Option<Value>>,
}

impl TimestampableListener {
    /// `setClock()`.
    pub fn set_clock(&self, clock: Value) {
        *self.clock.lock().unwrap_or_else(PoisonError::into_inner) = Some(clock);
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

    /// `prePersist()`: a field that the application did not set gets the time.
    ///
    /// # Errors
    ///
    /// Those of the entity.
    pub fn pre_persist(&self, args: &LifecycleEventArgs) -> Outcome<()> {
        let entity = Entity::new(args.get_object_manager(), args.get_object())?;
        let Some(config) = CONFIGURATIONS.get(entity.manager, &entity.class)? else {
            return Ok(());
        };
        for field in config.mapping.update.iter().chain(&config.mapping.create) {
            if entity.get(field)?.is_null() {
                self.update_field(&entity, field)?;
            }
        }
        Ok(())
    }

    /// `onFlush()`.
    ///
    /// # Errors
    ///
    /// Those of the entities.
    pub fn on_flush(&self, args: &ManagerEventArgs) -> Outcome<()> {
        let manager = args.get_object_manager();
        let unit = manager.get_unit_of_work();
        let updates = unit.get_scheduled_entity_updates();
        for object in unit
            .get_scheduled_entity_insertions()
            .iter()
            .chain(&updates)
        {
            self.update(manager, unit, object)?;
        }
        Ok(())
    }

    /// The fields of one entity of the flush.
    fn update(
        &self,
        manager: &Arc<dyn EntityManagerInterface>,
        unit: &UnitOfWork,
        object: &Object,
    ) -> Outcome<()> {
        let entity = Entity::new(manager, object)?;
        let Some(config) = CONFIGURATIONS.get(manager, &entity.class)? else {
            return Ok(());
        };
        let changes = unit.get_entity_change_set(object);
        let is_new = unit.is_scheduled_for_insert(object);
        let mut fields = Vec::new();
        // A value that the application gave stays.
        let is_null = |field: &str| change(&changes, field).is_some_and(|(_, new)| new.is_null());
        if is_new {
            let create = config.mapping.create.iter();
            fields.extend(create.filter(|field: &&String| is_null(field)));
        }
        let update = config.mapping.update.iter();
        fields.extend(update.filter(|field: &&String| {
            change(&changes, field).is_none() || (is_new && is_null(field))
        }));
        if !is_new {
            for tracked in &config.mapping.change {
                if change(&changes, &tracked.field).is_none()
                    && is_reached(&entity, tracked, &changes)?
                {
                    fields.push(&tracked.field);
                }
            }
        }
        for field in &fields {
            self.update_field(&entity, field)?;
        }
        if fields.is_empty() {
            return Ok(());
        }
        entity.recompute()
    }

    /// `updateField()`.
    fn update_field(&self, entity: &Entity<'_>, field: &str) -> Outcome<()> {
        let old = entity.get(field)?;
        let new = self.now(entity, field)?;
        entity.set(field, new.clone())?;
        let object = Value::Object(Arc::clone(&entity.object));
        if object.is_a(r"Doctrine\Persistence\NotifyPropertyChanged") {
            entity
                .unit()
                .property_changed(&entity.object, field, old, new)?;
        }
        Ok(())
    }

    /// `getDateValue()`.
    fn now(&self, entity: &Entity<'_>, field: &str) -> Outcome {
        let class = entity.class.read();
        let kind = class.get_field_mapping(field)?.r#type.clone();
        drop(class);
        let clock = self.clock.lock().unwrap_or_else(PoisonError::into_inner);
        let clock = clock.clone();
        let now = match clock {
            Some(clock) => clock.call("now", &[])?,
            None => construct("DateTimeImmutable", &[])?,
        };
        let now = match kind.as_str() {
            "integer" => now.call("getTimestamp", &[])?,
            kind if IMMUTABLE_TYPES.contains(&kind) => now,
            _ => date_of(&now).map_or(now, |date| DateTime::object((&date).into())),
        };
        to_php(entity, &now, &kind)
    }
}

/// Whether a tracked field of the entity changed as the mapping wants.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn is_reached(entity: &Entity<'_>, config: &Tracked, changes: &PhpArray) -> Outcome<bool> {
    let mut tracked = config.source.as_str();
    let mut child = None;
    if change(changes, tracked).is_none()
        && let Some((field, rest)) = tracked.split_once('.')
    {
        tracked = field;
        child = rest.split('.').next();
    }
    let Some((_, mut value)) = change(changes, tracked) else {
        return Ok(false);
    };
    if let Some(child) = child {
        let Value::Object(object) = &value else {
            return Err(Thrown::new(
                r"Gedmo\Exception\UnexpectedValueException",
                format!(
                    "Field - [{tracked}] is expected to be object in class - {}",
                    entity.class.read().get_name()
                ),
                0,
            ));
        };
        value = Entity::new(entity.manager, object)?.get(child)?;
    }
    let Some(wanted) = &config.value else {
        return Ok(true);
    };
    let wanted = Value::from(wanted.as_str());
    let kind = entity.class.read().get_type_of_field(tracked);
    let wanted = match kind {
        Some(kind) => to_php(entity, &wanted, &kind)?,
        None => wanted,
    };
    Ok(same(&value, &wanted))
}

/// `convertToPHPValue()`.
fn to_php(entity: &Entity<'_>, value: &Value, kind: &str) -> Outcome {
    let connection = entity.manager.get_connection();
    run_now(async {
        let value = connection.convert_to_php_value(value, kind).await;
        value.map_err(|error| from_dbal(&error))
    })
}
