//! `<gedmo:loggable/>` and `<gedmo:versioned/>`: each change of an entity
//! makes an entry in a log.
//!
//! Port of `Loggable/LoggableListener.php`, its XML driver and its event
//! adapter.
//!
//! Upstream: gedmo/doctrine-extensions src/Loggable/LoggableListener.php

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use php_class::{Outcome, Php as _};
use php2rs_compatibility_tools::php_array;
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::event::{
    LifecycleEventArgs, LoadClassMetadataEventArgs, ManagerEventArgs,
};
use php2rs_doctrine_orm::internal::object_id;
use php2rs_doctrine_orm::mapping::ClassMetadataInfo;
use php2rs_doctrine_orm::mapping::driver::XmlElement;
use php2rs_doctrine_orm::object::find_method;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_persistence::php_reflection::class_exists;

use crate::entity::{Entity, change};
use crate::mapping::{Configuration, Configurations, Mapping, extension, invalid, marked};

/// The name of the class.
pub const CLASS: &str = r"Gedmo\Loggable\LoggableListener";

const DEFAULT_ENTRY: &str = r"Gedmo\Loggable\Entity\LogEntry";

static CONFIGURATIONS: Configurations<Log> = Configurations::new();

type Manager = Arc<dyn EntityManagerInterface>;

/// The class of the entries, and the fields that they keep.
#[derive(Clone, Debug, Default, PartialEq)]
struct Log {
    is_loggable: bool,
    entry: Option<String>,
    versioned: Vec<String>,
}

impl Mapping for Log {
    fn read(&mut self, element: &XmlElement, class: &ClassMetadataInfo) -> Outcome<()> {
        let name = class.get_name();
        if let Some(loggable) = extension(element, "loggable") {
            self.is_loggable = true;
            if let Some(entry) = loggable.attr("log-entry-class") {
                let entry = related_class(name, entry)
                    .ok_or_else(|| invalid(format!("LogEntry class: {entry} does not exist.")))?;
                self.entry = Some(entry);
            }
        }
        let places = [
            ("field", "name"),
            ("many-to-one", "field"),
            ("one-to-one", "field"),
            ("embedded", "name"),
        ];
        for (tag, attribute) in places {
            for (field, _) in marked(element, tag, attribute, "versioned") {
                if class.is_association_inverse_side(&field) {
                    return Err(invalid(format!(
                        "Cannot version [{field}] as it is not the owning side in object - {name}"
                    )));
                }
                self.versioned.push(field);
            }
        }
        if !class.is_mapped_superclass && !self.versioned.is_empty() && !self.is_loggable {
            return Err(invalid(format!(
                "Class must be annotated with Loggable annotation in order to track versioned \
                 fields in class - {name}"
            )));
        }
        Ok(())
    }
}

/// `getRelatedClassName()`.
fn related_class(class: &str, name: &str) -> Option<String> {
    if class_exists(name) {
        return Some(name.to_owned());
    }
    let (namespace, _) = class.rsplit_once('\\')?;
    let name = format!("{namespace}\\{name}");
    class_exists(&name).then_some(name)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Create,
    Update,
    Remove,
}

impl Action {
    const fn name(self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Update => "update",
            Self::Remove => "remove",
        }
    }
}

/// An entry that waits for the identifier of an entity in the field `field`.
struct Related {
    entry: Object,
    field: String,
}

/// The entries that wait for the identifier of a new entity.
struct Waiting {
    /// The weak reference keeps the identity from a later entity: else that
    /// one gets the entries of an entity that a failed flush did not store.
    entity: Weak<dyn PhpObject>,
    /// The entry about the entity.
    entry: Option<Object>,
    /// The entries that name the entity.
    related: Vec<Related>,
}

#[derive(Default)]
struct State {
    actor_provider: Option<Value>,
    username: Option<String>,
    /// The new entities, by their identity.
    waiting: HashMap<usize, Waiting>,
}

impl State {
    /// The entries that wait for `entity`.
    fn waiting_for(&mut self, entity: &Object) -> &mut Waiting {
        self.waiting
            .retain(|_, known| known.entity.strong_count() > 0);
        let id = object_id(entity);
        self.waiting.entry(id).or_insert_with(|| Waiting {
            entity: Arc::downgrade(entity),
            entry: None,
            related: Vec::new(),
        })
    }
}

/// `LoggableListener`.
#[derive(Default)]
pub struct LoggableListener {
    state: Mutex<State>,
}

impl LoggableListener {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `setActorProvider()`.
    pub fn set_actor_provider(&self, provider: Value) {
        self.state().actor_provider = Some(provider);
    }

    /// `setUsername()`.
    ///
    /// # Errors
    ///
    /// The value has no name.
    pub fn set_username(&self, username: &Value) -> Outcome<()> {
        let name = name_of(username)?.ok_or_else(|| {
            Thrown::new(
                r"Gedmo\Exception\InvalidArgumentException",
                "Username must be a string, or object should have method getUserIdentifier, \
                 getUsername or __toString",
                0,
            )
        })?;
        self.state().username = Some(name);
        Ok(())
    }

    /// `getUsername()`.
    fn username(&self) -> Outcome {
        let (provider, username) = {
            let state = self.state();
            (state.actor_provider.clone(), state.username.clone())
        };
        let Some(provider) = provider else {
            return Ok(username.map_or(Value::Null, Value::from));
        };
        let actor = provider.call("getActor", &[])?;
        if actor.is_null() {
            return Ok(Value::Null);
        }
        let name = name_of(&actor)?;
        name.map(Value::from).ok_or_else(|| {
            Thrown::new(
                r"Gedmo\Exception\UnexpectedValueException",
                "The loggable extension requires the actor provider to return a string or an \
                 object implementing the \"getUserIdentifier()\", \"getUsername()\", or \
                 \"__toString()\" methods.",
                0,
            )
        })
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
            self.create_entry(manager, Action::Create, &object)?;
        }
        for object in unit.get_scheduled_entity_updates() {
            self.create_entry(manager, Action::Update, &object)?;
        }
        for object in unit.get_scheduled_entity_deletions() {
            self.create_entry(manager, Action::Remove, &object)?;
        }
        Ok(())
    }

    /// `postPersist()`: the entries get the identifier of a new entity.
    ///
    /// # Errors
    ///
    /// Those of the entities.
    pub fn post_persist(&self, args: &LifecycleEventArgs) -> Outcome<()> {
        let manager = args.get_object_manager();
        let id = object_id(args.get_object());
        let Some(waiting) = self.state().waiting.remove(&id) else {
            return Ok(());
        };
        let entity = Entity::new(manager, args.get_object())?;
        if let Some(entry) = waiting.entry {
            let entry = Entity::new(manager, &entry)?;
            let id = entity.flat_identifier()?;
            add_update(&entry, "objectId", Value::Null, id)?;
        }
        for Related { entry, field } in waiting.related {
            let entry = Entity::new(manager, &entry)?;
            let old = entry.get("data")?;
            let Value::Array(mut data) = old.clone() else {
                continue;
            };
            data.insert(field, entity.identifiers()?.into());
            add_update(&entry, "data", old, data.into())?;
        }
        Ok(())
    }

    /// `createLogEntry()`.
    fn create_entry(&self, manager: &Manager, action: Action, object: &Object) -> Outcome<()> {
        let entity = Entity::new(manager, object)?;
        let Some(config) = CONFIGURATIONS.get(manager, &entity.class)? else {
            return Ok(());
        };
        let class = config.mapping.entry.as_deref().unwrap_or(DEFAULT_ENTRY);
        let class = manager.get_class_metadata(class)?;
        let entry = class.read().new_instance()?;
        let value = Value::Object(Arc::clone(&entry));
        value.call("setAction", &[&action.name().into()])?;
        value.call("setUsername", &[&self.username()?])?;
        let name = entity.class.read().get_name().to_owned();
        value.call("setObjectClass", &[&name.into()])?;
        value.call("setLoggedAt", &[])?;
        if action == Action::Create && has_late_identifier(&entity) {
            self.state().waiting_for(object).entry = Some(Arc::clone(&entry));
        } else {
            value.call("setObjectId", &[&entity.flat_identifier()?])?;
        }
        let mut data = PhpArray::new();
        if action != Action::Remove && !config.mapping.versioned.is_empty() {
            data = self.data(&entity, &config, &entry)?;
            value.call("setData", &[&data.clone().into()])?;
        }
        if action == Action::Update && data.is_empty() {
            return Ok(());
        }
        let version = if action == Action::Create {
            1
        } else {
            new_version(&entity, class.read().get_name())?
        };
        value.call("setVersion", &[&version.into()])?;
        manager.persist(&entry)?;
        entity.unit().compute_change_set_now(&class, &entry)
    }

    /// `getObjectChangeSetData()`.
    fn data(
        &self,
        entity: &Entity<'_>,
        config: &Configuration<Log>,
        entry: &Object,
    ) -> Outcome<PhpArray> {
        let changes = entity.unit().get_entity_change_set(&entity.object);
        let mut data = PhpArray::new();
        for (key, _) in changes.iter() {
            let field = key.to_value().text()?;
            if !config.mapping.versioned.contains(&field) {
                continue;
            }
            let Some((_, mut value)) = change(&changes, &field) else {
                continue;
            };
            let is_entity = entity.class.read().is_single_valued_association(&field);
            if is_entity && let Value::Object(object) = &value {
                let identifiers = Entity::new(entity.manager, object)?.identifiers()?;
                if identifiers.is_empty() {
                    let related = Related {
                        entry: Arc::clone(entry),
                        field: field.clone(),
                    };
                    self.state().waiting_for(object).related.push(related);
                    value = Value::Null;
                } else {
                    value = identifiers.into();
                }
            }
            data.insert(field, value);
        }
        Ok(data)
    }
}

/// The name of a user.
fn name_of(user: &Value) -> Outcome<Option<String>> {
    let Value::Object(object) = user else {
        return Ok(match user {
            Value::String(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        });
    };
    for method in ["getUserIdentifier", "getUsername", "__toString"] {
        if find_method(object.class(), method).is_some() {
            return user.call(method, &[])?.text().map(Some);
        }
    }
    Ok(None)
}

/// Whether the entity gets its identifier after the insertion.
fn has_late_identifier(entity: &Entity<'_>) -> bool {
    let class = entity.class.read();
    class.is_identifier_composite
        || class
            .id_generator
            .as_ref()
            .is_some_and(php2rs_doctrine_orm::id::IdGenerator::is_post_insert_generator)
}

/// Changes an entry that the flush writes already.
fn add_update(entry: &Entity<'_>, field: &str, old: Value, new: Value) -> Outcome<()> {
    entry.unit().schedule_extra_update(
        &entry.object,
        php_array![field => Value::from(PhpArray::list([old, new.clone()]))],
    );
    entry.set_stored(field, new)
}

/// `getNewVersion()`.
fn new_version(entity: &Entity<'_>, entry: &str) -> Outcome<i64> {
    let query = entity.manager.create_query(&format!(
        "SELECT MAX(log.version) FROM {entry} log WHERE log.objectId = :objectId AND \
         log.objectClass = :objectClass"
    ));
    query.set_parameter("objectId", entity.flat_identifier()?, None);
    let class = entity.class.read().get_name().to_owned();
    query.set_parameter("objectClass", class, None);
    Ok(run_now(query.get_single_scalar_result())?.int() + 1)
}
