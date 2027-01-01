//! `<gedmo:sortable-position/>` and `<gedmo:sortable-group/>`: an entity keeps
//! its place in a list. A new, moved or deleted entity moves the others of
//! its group.
//!
//! Port of `Sortable/SortableListener.php`, its XML driver and its event
//! adapter.
//!
//! Upstream: gedmo/doctrine-extensions src/Sortable/SortableListener.php

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use php_class::{Outcome, Php as _, loose, same};
use php2rs_compatibility_tools::value::{Object, PhpArray, Value, ops};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::event::{
    LifecycleEventArgs, LoadClassMetadataEventArgs, ManagerEventArgs, PreUpdateEventArgs,
};
use php2rs_doctrine_orm::internal::object_id;
use php2rs_doctrine_orm::mapping::driver::XmlElement;
use php2rs_doctrine_orm::mapping::{ClassMetadata, ClassMetadataInfo};
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_orm::unit_of_work::STATE_MANAGED;

use crate::entity::{Entity, change};
use crate::mapping::{Configuration, Configurations, Mapping, fields, invalid, is_integer, marked};

/// The name of the class.
pub const CLASS: &str = r"Gedmo\Sortable\SortableListener";

static CONFIGURATIONS: Configurations<Sorting> = Configurations::new();

type Manager = Arc<dyn EntityManagerInterface>;

/// The field with the position, and the fields that make a group.
#[derive(Clone, Debug, Default, PartialEq)]
struct Sorting {
    position: String,
    groups: Vec<String>,
}

type Config = Configuration<Sorting>;

impl Mapping for Sorting {
    fn read(&mut self, element: &XmlElement, class: &ClassMetadataInfo) -> Outcome<()> {
        for (field, _) in fields(element, "sortable-position") {
            if !is_integer(class, &field)? {
                return Err(invalid(format!(
                    "Sortable position field - [{field}] type is not valid and must be 'integer' \
                     in class - {}",
                    class.get_name()
                )));
            }
            self.position = field;
        }
        let places = [
            ("field", "name"),
            ("many-to-one", "field"),
            ("many-to-many", "field"),
        ];
        for (tag, attribute) in places {
            let groups = marked(element, tag, attribute, "sortable-group");
            self.groups
                .extend(groups.into_iter().map(|(field, _)| field));
        }
        if !class.is_mapped_superclass && self.position.is_empty() && !self.groups.is_empty() {
            return Err(invalid(format!(
                "Missing property: 'position' in class - {}",
                class.get_name()
            )));
        }
        Ok(())
    }
}

/// How much the entities of a part of a list move.
#[derive(Clone)]
struct Delta {
    start: i64,
    /// The first position that stays; negative for no end.
    stop: i64,
    by: i64,
    exclude: Vec<Object>,
}

impl Delta {
    const fn new(start: i64, stop: i64, by: i64) -> Self {
        Self {
            start,
            stop,
            by,
            exclude: Vec::new(),
        }
    }
}

/// What moves in one group.
#[derive(Clone)]
struct Relocation {
    config: Arc<Config>,
    groups: Groups,
    deltas: Vec<Delta>,
}

/// The values of the fields that make a group.
type Groups = Vec<(String, Value)>;

#[derive(Default)]
struct State {
    relocations: Vec<(String, Relocation)>,
    persistence_needed: bool,
    max_positions: HashMap<String, i64>,
}

impl State {
    fn relocation(&self, hash: &str) -> Option<&Relocation> {
        let mut relocations = self.relocations.iter();
        relocations
            .find(|(known, _)| known == hash)
            .map(|(_, relocation)| relocation)
    }

    /// `addRelocation()`.
    fn add(&mut self, hash: &str, config: &Arc<Config>, groups: &Groups, new: Delta) {
        let index = self
            .relocations
            .iter()
            .position(|(known, _)| known == hash)
            .unwrap_or_else(|| {
                let relocation = Relocation {
                    config: Arc::clone(config),
                    groups: groups.clone(),
                    deltas: Vec::new(),
                };
                self.relocations.push((hash.to_owned(), relocation));
                self.relocations.len() - 1
            });
        let deltas = &mut self.relocations[index].1.deltas;
        for known in deltas.iter_mut() {
            if known.start == new.start && known.stop == new.stop {
                known.by += new.by;
                known.exclude.extend(new.exclude);
                return;
            }
            // The queries for the deleted entities must not move a new one.
            if known.by == -1 && new.by == 1 {
                known.exclude.extend(new.exclude.iter().cloned());
            }
        }
        deltas.push(new);
    }
}

/// `SortableListener`.
#[derive(Default)]
pub struct SortableListener {
    state: Mutex<State>,
}

impl SortableListener {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Forgets what a flush that failed, or an entity that no flush stored,
    /// left. PHP has no such method: there, a request starts with a new
    /// listener.
    pub fn reset(&self) {
        *self.state() = State::default();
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

    /// `onFlush()`: finds what moves.
    ///
    /// # Errors
    ///
    /// Those of the entities and of the database.
    pub fn on_flush(&self, args: &ManagerEventArgs) -> Outcome<()> {
        self.state().persistence_needed = true;
        let manager = args.get_object_manager();
        let unit = manager.get_unit_of_work();
        for object in unit.get_scheduled_entity_deletions() {
            if let Some((entity, config)) = sorted(manager, &object)? {
                self.delete(&entity, &config)?;
            }
        }
        // As in PHP, of two entities with the same position only the last one
        // counts.
        let mut updates = BTreeMap::new();
        for object in unit.get_scheduled_entity_updates() {
            if let Some((entity, config)) = sorted(manager, &object)? {
                let position = entity.get(&config.mapping.position)?;
                let position = (!position.is_null()).then(|| position.int());
                updates.insert(position, (entity, config));
            }
        }
        for (entity, config) in updates.values().rev() {
            self.update(entity, config)?;
        }
        for object in unit.get_scheduled_entity_insertions() {
            if let Some((entity, config)) = sorted(manager, &object)? {
                self.insert(&entity, &config)?;
            }
        }
        Ok(())
    }

    /// `prePersist()`: reads the last position of the group.
    ///
    /// # Errors
    ///
    /// Those of the database.
    pub fn pre_persist(&self, args: &LifecycleEventArgs) -> Outcome<()> {
        if let Some((entity, config)) = sorted(args.get_object_manager(), args.get_object())? {
            let groups = groups_of(&entity, &config)?;
            self.max_position(&entity, &config, &groups)?;
        }
        Ok(())
    }

    /// `postPersist()` and `postRemove()`: the queries run in the transaction
    /// of the flush.
    ///
    /// # Errors
    ///
    /// Those of the database.
    pub fn after(&self, args: &LifecycleEventArgs) -> Outcome<()> {
        self.persist_relocations(args.get_object_manager())
    }

    /// `preUpdate()`.
    ///
    /// # Errors
    ///
    /// Those of the database.
    pub fn pre_update(&self, args: &PreUpdateEventArgs) -> Outcome<()> {
        self.persist_relocations(args.get_object_manager())
    }

    /// `postFlush()`: the entities in memory get the positions of the
    /// database.
    ///
    /// # Errors
    ///
    /// Those of the entities.
    pub fn post_flush(&self, args: &ManagerEventArgs) -> Outcome<()> {
        let manager = args.get_object_manager();
        let relocations = self.state().relocations.clone();
        let mut moved = Vec::new();
        for (hash, relocation) in relocations {
            let max = self.known_max(&hash);
            for delta in &relocation.deltas {
                if delta.start <= max && delta.by != 0 {
                    move_entities(manager, &relocation, delta, &mut moved)?;
                }
            }
            for each in &moved {
                set_field(
                    &each.entity,
                    &each.field,
                    each.old.clone(),
                    each.new.clone(),
                )?;
            }
            let mut state = self.state();
            state.relocations.retain(|(known, _)| *known != hash);
            state.max_positions.remove(&hash);
        }
        Ok(())
    }

    fn known_max(&self, hash: &str) -> i64 {
        let state = self.state();
        state.max_positions.get(hash).copied().unwrap_or_default()
    }

    /// `processInsert()`.
    fn insert(&self, entity: &Entity<'_>, config: &Arc<Config>) -> Outcome<()> {
        let old = entity.get(&config.mapping.position)?;
        let groups = groups_of(entity, config)?;
        let (hash, max) = self.max_position(entity, config, &groups)?;
        let mut new = if old.is_null() { -1 } else { old.int() };
        if new < 0 {
            // -1 is the end of the list.
            new = (new + max + 2).max(0);
        }
        new = new.min(max + 1);
        let mut relocation = Delta::new(new, -1, 1);
        relocation.exclude.push(Arc::clone(&entity.object));
        {
            let mut state = self.state();
            let moved: i64 = state.relocation(&hash).map_or(0, |known| {
                let deltas = known.deltas.iter();
                deltas
                    .filter(|delta| delta.start <= new && (delta.stop > new || delta.stop < 0))
                    .map(|delta| delta.by)
                    .sum()
            });
            new += moved;
            state.add(&hash, config, &groups, relocation);
        }
        if old.is_null() || old.int() < 0 {
            set_field(entity, &config.mapping.position, old, new.into())?;
        }
        Ok(())
    }

    /// `processUpdate()`.
    fn update(&self, entity: &Entity<'_>, config: &Arc<Config>) -> Outcome<()> {
        let changes = entity.unit().get_entity_change_set(&entity.object);
        let position = change(&changes, &config.mapping.position);
        let groups = groups_of(entity, config)?;
        let is_moved = self.leave_group(entity, config, &groups, &changes)?;
        let (hash, max) = self.max_position(entity, config, &groups)?;
        let (mut old, mut new) = match &position {
            // The new group has nothing yet.
            Some(_) if is_moved && max == -1 => (-1, -1),
            Some((old, new)) => (old.int(), new.int()),
            None if is_moved => {
                let position = entity.get(&config.mapping.position)?.int();
                (position, position)
            }
            None => return Ok(()),
        };
        if !is_moved && position.is_some_and(|(old, new)| loose(&old, &new)) {
            return Ok(());
        }
        if is_moved {
            old = -1;
        }
        if new < 0 {
            // -1 is the end of the list.
            let end = if old == -1 { max + 2 } else { max + 1 };
            new = (new + end).max(0);
        } else if new > max {
            new = if is_moved { max + 1 } else { max };
        }
        let delta = if old == -1 {
            Some(Delta::new(new, -1, 1))
        } else if new < old {
            Some(Delta::new(new, old, 1))
        } else if new > old {
            Some(Delta::new(old + 1, new + 1, -1))
        } else {
            None
        };
        if let Some(delta) = delta {
            self.state().add(&hash, config, &groups, delta);
        }
        set_field(entity, &config.mapping.position, old.into(), new.into())
    }

    /// Closes the place of an entity in its old group, and says whether the
    /// entity has a new group.
    fn leave_group(
        &self,
        entity: &Entity<'_>,
        config: &Arc<Config>,
        groups: &Groups,
        changes: &PhpArray,
    ) -> Outcome<bool> {
        let mut is_moved = false;
        let mut old = groups.clone();
        for (group, value) in &mut old {
            if let Some((before, _)) = change(changes, group) {
                is_moved = true;
                *value = before;
            }
        }
        if !is_moved {
            return Ok(false);
        }
        let (hash, max) = self.max_position(entity, config, &old)?;
        let position = match change(changes, &config.mapping.position) {
            Some((old, _)) => old,
            None => entity.get(&config.mapping.position)?,
        };
        let delta = Delta::new(position.int() + 1, max + 1, -1);
        self.state().add(&hash, config, &old, delta);
        Ok(true)
    }

    /// `processDeletion()`.
    fn delete(&self, entity: &Entity<'_>, config: &Arc<Config>) -> Outcome<()> {
        let position = entity.get(&config.mapping.position)?.int();
        let groups = groups_of(entity, config)?;
        let (hash, _) = self.max_position(entity, config, &groups)?;
        let delta = Delta::new(position, -1, -1);
        self.state().add(&hash, config, &groups, delta);
        Ok(())
    }

    /// `persistRelocations()`.
    fn persist_relocations(&self, manager: &Manager) -> Outcome<()> {
        let relocations = {
            let state = self.state();
            if !state.persistence_needed {
                return Ok(());
            }
            state.relocations.clone()
        };
        for (hash, relocation) in &relocations {
            let max = self.known_max(hash);
            for delta in &relocation.deltas {
                if delta.start <= max && delta.by != 0 {
                    update_positions(manager, relocation, delta)?;
                }
            }
        }
        self.state().persistence_needed = false;
        Ok(())
    }

    /// `getHash()` and `getMaxPosition()`: the name of the group and its last
    /// position, which is -1 when it has nothing.
    fn max_position(
        &self,
        entity: &Entity<'_>,
        config: &Config,
        groups: &Groups,
    ) -> Outcome<(String, i64)> {
        let hash = hash_of(config, groups)?;
        if let Some(max) = self.state().max_positions.get(&hash) {
            return Ok((hash, *max));
        }
        let max = if has_new(entity.manager, groups)? {
            -1
        } else {
            read_max_position(entity, config, groups)?
        };
        self.state().max_positions.insert(hash.clone(), max);
        Ok((hash, max))
    }
}

/// The entity and its mapping, when it has a position.
fn sorted<'a>(manager: &'a Manager, object: &Object) -> Outcome<Option<(Entity<'a>, Arc<Config>)>> {
    let entity = Entity::new(manager, object)?;
    let config = CONFIGURATIONS.get(manager, &entity.class)?;
    Ok(config.map(|config| (entity, config)))
}

/// `getGroups()`.
fn groups_of(entity: &Entity<'_>, config: &Config) -> Outcome<Groups> {
    let groups = config.mapping.groups.iter();
    groups
        .map(|group| Ok((group.clone(), entity.get(group)?)))
        .collect()
}

/// `getHash()`.
fn hash_of(config: &Config, groups: &Groups) -> Outcome<String> {
    let mut hash = config.class.clone();
    for (group, value) in groups {
        let value = match value {
            Value::Object(_) if value.is_a("DateTime") => {
                value.call("format", &[&"c".into()])?.text()?
            }
            Value::Object(object) => object_id(object).to_string(),
            value => ops::to_string(value)?.to_string_lossy().into_owned(),
        };
        let _ = write!(hash, "\0{group}\0{value}");
    }
    Ok(hash)
}

/// Whether the group is an entity that the database does not have yet.
fn has_new(manager: &Manager, groups: &Groups) -> Outcome<bool> {
    let unit = manager.get_unit_of_work();
    for (_, value) in groups {
        let Value::Object(object) = value else {
            continue;
        };
        if unit.is_scheduled_for_insert(object)
            || (!manager.is_transient(object.class())?
                && run_now(unit.get_entity_state(object))? != STATE_MANAGED)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `getMaxPosition()` of the adapter.
fn read_max_position(entity: &Entity<'_>, config: &Config, groups: &Groups) -> Outcome<i64> {
    let mut dql = format!(
        "SELECT MAX(n.{}) FROM {} n",
        config.mapping.position, config.class
    );
    let query = entity.manager.create_query("");
    for (index, (group, value)) in groups.iter().enumerate() {
        dql.push_str(if index == 0 { " WHERE " } else { " AND " });
        if value.is_null() {
            let _ = write!(dql, "n.{group} IS NULL");
        } else {
            let _ = write!(dql, "n.{group} = :group__{index}");
            let kind = entity.class.read().get_type_of_field(group);
            query.set_parameter(
                format!("group__{index}"),
                value.clone(),
                kind.as_deref().map(Into::into),
            );
        }
    }
    query.set_dql(&dql);
    query.use_query_cache(false);
    query.disable_result_cache();
    query.set_max_results(Some(1));
    let max = run_now(query.get_single_scalar_result())?;
    Ok(if max.is_null() { -1 } else { max.int() })
}

/// `updatePositions()`.
fn update_positions(manager: &Manager, relocation: &Relocation, delta: &Delta) -> Outcome<()> {
    let position = &relocation.config.mapping.position;
    let sign = if delta.by < 0 { '-' } else { '+' };
    let mut dql = format!(
        "UPDATE {} n SET n.{position} = n.{position} {sign} {} WHERE n.{position} >= {}",
        relocation.config.class,
        delta.by.abs(),
        delta.start
    );
    if delta.stop > 0 {
        let _ = write!(dql, " AND n.{position} < {}", delta.stop);
    }
    let mut parameters = PhpArray::new();
    for (group, value) in &relocation.groups {
        if value.is_null() {
            let _ = write!(dql, " AND n.{group} IS NULL");
        } else {
            let name = format!("val___{}", parameters.len());
            let _ = write!(dql, " AND n.{group} = :{name}");
            parameters.insert(name, value.clone());
        }
    }
    if !delta.exclude.is_empty() {
        let class = manager.get_class_metadata(&relocation.config.class)?;
        exclude(&class, &delta.exclude, &mut dql, &mut parameters)?;
    }
    let query = manager.create_query(&dql);
    query.set_parameters_array(&parameters);
    run_now(query.execute(None, None)).map(drop)
}

/// The condition that leaves out the new entities.
fn exclude(
    class: &ClassMetadata,
    entities: &[Object],
    dql: &mut String,
    parameters: &mut PhpArray,
) -> Outcome<()> {
    let class = class.read();
    if let [identifier] = class.get_identifier() {
        let mut ids = Vec::new();
        for entity in entities {
            let id = class.get_field_value(entity, identifier)?;
            if id.is_truthy() {
                ids.push(id);
            }
        }
        if !ids.is_empty() {
            parameters.insert("excluded", PhpArray::list(ids).into());
            let _ = write!(dql, " AND n.{identifier} NOT IN (:excluded)");
        }
        return Ok(());
    }
    for entity in entities {
        let mut conditions = Vec::new();
        for (identifier, value) in class.get_identifier_values(entity)?.iter() {
            let name = format!("val___{}", parameters.len());
            let identifier = ops::to_string(&identifier.to_value())?;
            conditions.push(format!("n.{} = :{name}", identifier.to_string_lossy()));
            parameters.insert(name, value.clone());
        }
        let _ = write!(dql, " AND NOT ({})", conditions.join(" AND "));
    }
    Ok(())
}

/// An entity that got another position in `postFlush()`.
struct Moved<'a> {
    entity: Entity<'a>,
    field: String,
    old: Value,
    new: Value,
}

/// The entities in memory that one delta moves.
fn move_entities<'a>(
    manager: &'a Manager,
    relocation: &Relocation,
    delta: &Delta,
    moved: &mut Vec<Moved<'a>>,
) -> Outcome<()> {
    let unit = manager.get_unit_of_work();
    let class = manager.get_class_metadata(&relocation.config.class)?;
    let root = class.read().root_entity_name.clone();
    let root_class = manager.get_class_metadata(&root)?;
    if CONFIGURATIONS.get(manager, &root_class)?.is_none() {
        return Ok(());
    }
    let position = &relocation.config.mapping.position;
    let map = unit.get_identity_map().into_iter();
    let objects = map.filter(|(name, _)| *name == root);
    for (_, object) in objects.flat_map(|(_, objects)| objects) {
        if manager.is_uninitialized_object(&Value::Object(Arc::clone(&object))) {
            continue;
        }
        let changes = unit.get_entity_change_set(&object);
        let mut fields = relocation.groups.iter().map(|(group, _)| group);
        if changes.contains_key(&position.as_str().into())
            || fields.any(|group| changes.contains_key(&group.as_str().into()))
        {
            continue;
        }
        let entity = Entity::new(manager, &object)?;
        let old = entity.get(position)?;
        let place = old.int();
        let is_inside = place >= delta.start && (delta.stop <= 0 || place < delta.stop);
        if !is_inside || !has_groups(&entity, &relocation.groups)? {
            continue;
        }
        let new = Value::Int(place + delta.by);
        entity.set(position, new.clone())?;
        let mut known = moved.iter_mut();
        if let Some(known) = known.find(|known| Arc::ptr_eq(&known.entity.object, &object)) {
            known.new = new;
        } else {
            moved.push(Moved {
                entity,
                field: position.clone(),
                old,
                new,
            });
        }
    }
    Ok(())
}

/// Whether the entity is in the group.
fn has_groups(entity: &Entity<'_>, groups: &Groups) -> Outcome<bool> {
    for (group, wanted) in groups {
        let value = entity.get(group)?;
        let is_equal = match (&value, wanted) {
            (Value::Object(a), Value::Object(b)) if !Arc::ptr_eq(a, b) => {
                if value.is_a(r"Doctrine\Common\Comparable") {
                    value.call("compareTo", &[wanted])?.int() == 0
                } else {
                    loose(&value, wanted)
                }
            }
            _ => same(&value, wanted),
        };
        if !is_equal {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `setFieldValue()`.
fn set_field(entity: &Entity<'_>, field: &str, old: Value, new: Value) -> Outcome<()> {
    entity.set(field, new.clone())?;
    entity
        .unit()
        .property_changed(&entity.object, field, old, new)?;
    entity.recompute()
}
