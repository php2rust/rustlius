//! Port of `Tree/Strategy/ORM/Nested.php`.
//!
//! Upstream: gedmo/doctrine-extensions src/Tree/Strategy/ORM/Nested.php

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use php_class::{Outcome, Php as _, same};
use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject, Thrown, Value};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::internal::object_id;
use php2rs_doctrine_orm::object::find_method;
use php2rs_doctrine_orm::query::context::HYDRATE_OBJECT;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_persistence::php_reflection::ReflectionProperty;

use super::mapping::{CONFIGURATIONS, Nested};
use crate::entity::{Entity, change};
use crate::mapping::Configuration;

type Config = Configuration<Nested>;
type Manager = Arc<dyn EntityManagerInterface>;

/// Where an entity goes, as seen from another one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position {
    PrevSibling,
    NextSibling,
    FirstChild,
    LastChild,
}

#[derive(Default)]
struct State {
    /// The last number of each class, while one flush adds trees.
    edges: HashMap<String, i64>,
    /// The places that the application chose, by the identity of the entity.
    /// The weak reference keeps the identity from a later entity: else that
    /// one goes to the place of an entity whose move failed.
    positions: HashMap<usize, (Weak<dyn PhpObject>, Position)>,
    /// The entities that wait for their parent, by its identity.
    delayed: HashMap<usize, Vec<(Object, Position)>>,
    /// The sibling of each entity whose class has no property for it. PHP
    /// writes it to a new property of the entity.
    siblings: HashMap<usize, (Weak<dyn PhpObject>, Object)>,
}

/// `Nested`.
#[derive(Default)]
pub struct Strategy {
    state: Mutex<State>,
}

/// The numbers of an entity, and where its branch goes.
struct Move<'a> {
    entity: &'a Entity<'a>,
    config: &'a Config,
    position: Position,
    is_new: bool,
    left: i64,
    right: i64,
    level: i64,
    root: Value,
    /// The parent that a place next to a sibling gives.
    new_parent: Option<Value>,
}

/// The start of the branch in its new tree, and that tree.
struct Target {
    start: i64,
    root: Value,
}

/// Whether the class of the entity has the property `sibling`.
pub(super) fn has_sibling(entity: &Object) -> bool {
    ReflectionProperty::new(entity.class(), "sibling").is_ok()
}

impl Strategy {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `setNodePosition()`: the place that the entity gets in the next flush.
    pub fn set_node_position(&self, entity: &Object, position: Position) {
        let mut state = self.state();
        state
            .positions
            .retain(|_, (entity, _)| entity.strong_count() > 0);
        let known = (Arc::downgrade(entity), position);
        state.positions.insert(object_id(entity), known);
    }

    /// `$node->sibling = $sibling`, for a class without that property.
    pub(super) fn set_sibling(&self, entity: &Object, sibling: &Object) {
        let mut state = self.state();
        state
            .siblings
            .retain(|_, (entity, _)| entity.strong_count() > 0);
        let known = (Arc::downgrade(entity), Arc::clone(sibling));
        state.siblings.insert(object_id(entity), known);
    }

    /// `$node->getSibling()` or `$node->sibling`.
    fn sibling_of<'a>(&self, entity: &Entity<'a>) -> Outcome<Option<Entity<'a>>> {
        let node = Value::Object(Arc::clone(&entity.object));
        let sibling = if find_method(entity.object.class(), "getSibling").is_some() {
            node.call("getSibling", &[])?
        } else if has_sibling(&entity.object) {
            node.get("sibling")?
        } else {
            let state = self.state();
            let known = state.siblings.get(&object_id(&entity.object));
            known.map_or(Value::Null, |(_, sibling)| {
                Value::Object(Arc::clone(sibling))
            })
        };
        match sibling {
            Value::Object(sibling) => Entity::new(entity.manager, &sibling).map(Some),
            _ => Ok(None),
        }
    }

    /// `onFlushEnd()`.
    pub(super) fn end_flush(&self) {
        let mut state = self.state();
        state.edges.clear();
        // All parents have their place now.
        state.delayed.clear();
    }

    /// `processScheduledInsertion()`.
    pub(super) fn insert(entity: &Entity<'_>, config: &Config) -> Outcome<()> {
        let mapping = &config.mapping;
        entity.set(&mapping.left, 0.into())?;
        entity.set(&mapping.right, 0.into())?;
        if let Some(level) = &mapping.level {
            entity.set(level, 0.into())?;
        }
        if let Some(root) = &mapping.root
            && !entity.class.read().has_association(root)
        {
            entity.set(root, 0.into())?;
        }
        Ok(())
    }

    /// `processScheduledUpdate()`.
    pub(super) fn update(&self, entity: &Entity<'_>, config: &Config) -> Outcome<()> {
        let mapping = &config.mapping;
        let changes = entity.unit().get_entity_change_set(&entity.object);
        if let Some(root) = &mapping.root
            && change(&changes, root).is_some()
        {
            return Err(unexpected(
                "Root cannot be changed manually, change parent instead".to_owned(),
            ));
        }
        let is_placed = self
            .state()
            .positions
            .contains_key(&object_id(&entity.object));
        if let Some((left, _)) = change(&changes, &mapping.left)
            && is_placed
        {
            let parent = entity.get(&mapping.parent)?;
            // The application changed the number only to start this update.
            entity
                .unit()
                .set_entity_change_set(&entity.object, PhpArray::new());
            entity.set_stored(&mapping.left, left)?;
            for (field, _) in changes.iter() {
                let field = field.to_value().text()?;
                if field != mapping.left
                    && let Some((old, new)) = change(&changes, &field)
                {
                    entity.set_original(&field, old);
                    entity.set(&field, new)?;
                }
            }
            entity.recompute()?;
            return self.update_node(entity, config, &parent, Position::FirstChild);
        }
        match change(&changes, &mapping.parent) {
            Some((_, parent)) => self.update_node(entity, config, &parent, Position::FirstChild),
            None => Ok(()),
        }
    }

    /// `processPostPersist()`.
    pub(super) fn place(&self, entity: &Entity<'_>, config: &Config) -> Outcome<()> {
        let parent = entity.get(&config.mapping.parent)?;
        self.update_node(entity, config, &parent, Position::LastChild)
    }

    /// `processScheduledDelete()`: deletes the branch of the entity too, and
    /// closes the place.
    pub(super) fn delete(entity: &Entity<'_>, config: &Config) -> Outcome<()> {
        let mapping = &config.mapping;
        let left = entity.get(&mapping.left)?.int();
        let right = entity.get(&mapping.right)?.int();
        if left == 0 || right == 0 {
            return Ok(());
        }
        let root = root_of(entity, config)?;
        let size = right - left + 1;
        if size > 2 {
            let mut dql = format!(
                "SELECT node FROM {} node WHERE node.{} BETWEEN ?1 AND ?2",
                config.class, mapping.left
            );
            in_root(&mut dql, config);
            let query = entity.manager.create_query(&dql);
            query.set_parameter(1, left, None);
            query.set_parameter(2, right, None);
            if mapping.root.is_some() {
                query.set_parameter("rid", root.clone(), None);
            }
            let nodes = run_now(query.get_result(HYDRATE_OBJECT))?;
            for (_, node) in nodes.pairs()? {
                if let Value::Object(node) = node {
                    entity.unit().schedule_for_delete(&node)?;
                }
            }
        }
        shift(entity.manager, config, right + 1, -size, &root)
    }

    /// `updateNode()`: moves the entity with its branch to `parent`.
    pub(super) fn update_node(
        &self,
        entity: &Entity<'_>,
        config: &Config,
        parent: &Value,
        position: Position,
    ) -> Outcome<()> {
        let mapping = &config.mapping;
        let left = entity.get(&mapping.left)?.int();
        let right = entity.get(&mapping.right)?.int();
        let is_new = left == 0 && right == 0;
        let id = object_id(&entity.object);
        let chosen = self.state().positions.get(&id).map(|(_, place)| *place);
        let mut step = Move {
            entity,
            config,
            position: chosen.unwrap_or(position),
            is_new,
            left: if is_new { 1 } else { left },
            right: if is_new { 2 } else { right },
            level: 0,
            root: root_of(entity, config)?,
            new_parent: None,
        };
        let target = if let Value::Object(parent) = parent {
            let parent = Entity::new(entity.manager, parent)?;
            let is_waiting =
                parent.get(&mapping.left)?.int() == 0 && parent.get(&mapping.right)?.int() == 0;
            if is_waiting {
                // The order of the flush gives the parent its place later.
                let mut state = self.state();
                let waiting = state.delayed.entry(object_id(&parent.object)).or_default();
                waiting.push((Arc::clone(&entity.object), step.position));
                return Ok(());
            }
            self.below(&mut step, &parent)?
        } else if mapping.root.is_none() {
            self.at_top(&mut step)?
        } else {
            let root = mapping.root.as_deref().unwrap_or_default();
            let is_entity = entity.class.read().is_single_valued_association(root);
            Target {
                start: 1,
                root: if is_entity {
                    Value::Object(Arc::clone(&entity.object))
                } else {
                    entity.identifier()?
                },
            }
        };
        if is_new {
            step.store(&target)?;
        } else {
            step.shift(&target)?;
        }
        let waiting = self.state().delayed.remove(&id).unwrap_or_default();
        let parent = Value::Object(Arc::clone(&entity.object));
        for (object, position) in waiting {
            let child = Entity::new(entity.manager, &object)?;
            self.update_node(&child, config, &parent, position)?;
        }
        Ok(())
    }

    /// The place of a branch that has a parent.
    fn below(&self, step: &mut Move<'_>, parent: &Entity<'_>) -> Outcome<Target> {
        let (entity, config) = (step.entity, step.config);
        let mapping = &config.mapping;
        let left = parent.get(&mapping.left)?.int();
        let right = parent.get(&mapping.right)?.int();
        let root = root_of(parent, config)?;
        let is_same_tree = !step.is_new && same(&step.root, &root);
        if is_same_tree && left >= step.left && right <= step.right {
            return Err(unexpected(format!(
                "Cannot set child as parent to node: {}",
                entity.identifier()?.text()?
            )));
        }
        if let Some(level) = &mapping.level {
            step.level = parent.get(level)?.int();
        }
        let sibling = self.sibling_of(entity)?;
        let start = match (step.position, &sibling) {
            (Position::PrevSibling, Some(sibling)) => {
                step.level += 1;
                sibling.get(&mapping.left)?.int()
            }
            (Position::NextSibling, Some(sibling)) => {
                step.level += 1;
                sibling.get(&mapping.right)?.int() + 1
            }
            (Position::PrevSibling, None) => {
                step.leave_parent(parent)?;
                left
            }
            (Position::NextSibling, None) => {
                step.leave_parent(parent)?;
                right + 1
            }
            (Position::LastChild, _) => {
                step.level += 1;
                right
            }
            (Position::FirstChild, _) => {
                step.level += 1;
                left + 1
            }
        };
        let size = step.size();
        shift(entity.manager, config, start, size, &root)?;
        if is_same_tree {
            step.follow(start, size)?;
        }
        let class = entity.class.read().get_name().to_owned();
        let known = self.state().edges.get(&class).copied();
        let edge = match known {
            Some(edge) => edge + if step.is_new { size } else { 0 },
            None => max(entity.manager, config, &root)? + 1,
        };
        self.state().edges.insert(class, edge);
        Ok(Target { start, root })
    }

    /// The place of a branch without a parent, when all trees share their
    /// numbers.
    fn at_top(&self, step: &mut Move<'_>) -> Outcome<Target> {
        let (entity, config) = (step.entity, step.config);
        let mapping = &config.mapping;
        let class = entity.class.read().get_name().to_owned();
        let known = self.state().edges.get(&class).copied();
        let edge = match known {
            Some(edge) => edge,
            None => max(entity.manager, config, &Value::Null)? + 1,
        };
        self.state().edges.insert(class, edge + 2);
        let sibling = self.sibling_of(entity)?;
        let start = match (step.position, &sibling) {
            (Position::PrevSibling, Some(sibling)) => sibling.get(&mapping.left)?.int(),
            (Position::NextSibling, Some(sibling)) => sibling.get(&mapping.right)?.int() + 1,
            (Position::PrevSibling | Position::NextSibling, None) => {
                entity.set(&mapping.parent, Value::Null)?;
                entity.recompute()?;
                if step.position == Position::PrevSibling {
                    1
                } else {
                    edge
                }
            }
            (Position::LastChild, _) => edge,
            (Position::FirstChild, _) => 1,
        };
        let size = step.size();
        shift(entity.manager, config, start, size, &Value::Null)?;
        if !step.is_new {
            step.follow(start, size)?;
        }
        Ok(Target {
            start,
            root: Value::Null,
        })
    }
}

impl Move<'_> {
    const fn size(&self) -> i64 {
        self.right - self.left + 1
    }

    /// The numbers of the branch after a shift of the tree by `size`.
    fn follow(&mut self, start: i64, size: i64) -> Outcome<()> {
        let mapping = &self.config.mapping;
        if self.left >= start {
            self.left += size;
            self.entity.set(&mapping.left, self.left.into())?;
        }
        if self.right >= start {
            self.right += size;
            self.entity.set(&mapping.right, self.right.into())?;
        }
        Ok(())
    }

    /// A place next to `parent`: the parent of that one is the new parent.
    fn leave_parent(&mut self, parent: &Entity<'_>) -> Outcome<()> {
        let mapping = &self.config.mapping;
        let new = parent.get(&mapping.parent)?;
        if new.is_null() {
            if self.is_new || mapping.root.as_ref() == Some(&mapping.parent) {
                return Err(unexpected(
                    "Cannot persist sibling for a root node, tree operation is not possible"
                        .to_owned(),
                ));
            }
            if mapping.root.is_none() {
                self.entity.set(&mapping.parent, new)?;
            }
        } else {
            self.entity.set(&mapping.parent, new.clone())?;
            self.new_parent = Some(new);
        }
        self.entity.recompute()
    }

    /// Writes the numbers of a new entity.
    fn store(&self, target: &Target) -> Outcome<()> {
        let entity = self.entity;
        let mapping = &self.config.mapping;
        let mut values = Vec::new();
        if let Some(root) = &mapping.root {
            values.push((root, target.root.clone()));
        }
        if let Some(parent) = &self.new_parent {
            values.push((&mapping.parent, parent.clone()));
        }
        let left = target.start;
        let right = left + self.size() - 1;
        let identifier = entity.class.read().get_single_identifier_field_name()?;
        let numbers = [(&mapping.left, left), (&mapping.right, right)];
        let mut sets: Vec<String> = (values.iter().enumerate())
            .map(|(index, (field, _))| format!("node.{field} = :value{index}"))
            .collect();
        if let Some(level) = &mapping.level {
            sets.push(format!("node.{level} = {}", self.level));
        }
        sets.extend(numbers.map(|(field, number)| format!("node.{field} = {number}")));
        let query = entity.manager.create_query(&format!(
            "UPDATE {} node SET {} WHERE node.{identifier} = :id",
            self.config.class,
            sets.join(", ")
        ));
        for (index, (_, value)) in values.iter().enumerate() {
            query.set_parameter(format!("value{index}"), value.clone(), None);
        }
        query.set_parameter("id", entity.identifier()?, None);
        run_now(query.execute(None, None))?;
        for (field, value) in values {
            entity.set_stored(field, value)?;
        }
        for (field, number) in numbers {
            entity.set_stored(field, number.into())?;
        }
        if let Some(level) = &mapping.level {
            entity.set_stored(level, self.level.into())?;
        }
        Ok(())
    }

    /// Moves the branch to its new place, and closes the old one.
    fn shift(&self, target: &Target) -> Outcome<()> {
        let (entity, config) = (self.entity, self.config);
        let level = match &config.mapping.level {
            Some(level) => self.level - entity.get(level)?.int(),
            None => 0,
        };
        let range = Range {
            first: self.left,
            last: self.right,
            delta: target.start - self.left,
            level,
        };
        shift_range(entity.manager, config, &range, &self.root, &target.root)?;
        shift(entity.manager, config, self.left, -self.size(), &self.root)
    }
}

fn root_of(entity: &Entity<'_>, config: &Config) -> Outcome {
    let root = config.mapping.root.as_ref();
    root.map_or(Ok(Value::Null), |root| entity.get(root))
}

/// The condition for the nodes of one tree.
fn in_root(dql: &mut String, config: &Config) {
    if let Some(root) = &config.mapping.root {
        dql.push_str(" AND node.");
        dql.push_str(root);
        dql.push_str(" = :rid");
    }
}

/// `max()`: the last number of a tree, or of the table.
pub(super) fn max(manager: &Manager, config: &Config, root: &Value) -> Outcome<i64> {
    let mapping = &config.mapping;
    let mut dql = format!(
        "SELECT MAX(node.{}) FROM {} node",
        mapping.right, config.class
    );
    let root = mapping
        .root
        .as_ref()
        .filter(|_| root.is_truthy())
        .map(|name| (name, root));
    if let Some((name, _)) = root {
        let _ = write!(dql, " WHERE node.{name} = :rid");
    }
    let query = manager.create_query(&dql);
    if let Some((_, root)) = root {
        query.set_parameter("rid", root.clone(), None);
    }
    Ok(run_now(query.get_single_scalar_result())?.int())
}

/// ` + 2` or ` - 2`.
fn added(delta: i64) -> String {
    let sign = if delta < 0 { '-' } else { '+' };
    format!("{sign} {}", delta.abs())
}

/// `shiftRL()`: adds `delta` to the numbers of a tree from `first`, in the
/// database and in memory.
pub(super) fn shift(
    manager: &Manager,
    config: &Config,
    first: i64,
    delta: i64,
    root: &Value,
) -> Outcome<()> {
    let mapping = &config.mapping;
    for field in [&mapping.left, &mapping.right] {
        let mut dql = format!(
            "UPDATE {} node SET node.{field} = node.{field} {} WHERE node.{field} >= {first}",
            config.class,
            added(delta)
        );
        in_root(&mut dql, config);
        let query = manager.create_query(&dql);
        if mapping.root.is_some() {
            query.set_parameter("rid", root.clone(), None);
        }
        run_now(query.execute(None, None))?;
    }
    for node in loaded(manager, config, root)? {
        for field in [&mapping.left, &mapping.right] {
            let number = node.get(field)?.int();
            if number >= first {
                node.set_stored(field, (number + delta).into())?;
            }
        }
    }
    Ok(())
}

/// A branch that moves by `delta` and gets other levels.
pub(super) struct Range {
    pub first: i64,
    pub last: i64,
    pub delta: i64,
    pub level: i64,
}

/// `shiftRangeRL()`.
pub(super) fn shift_range(
    manager: &Manager,
    config: &Config,
    range: &Range,
    root: &Value,
    target: &Value,
) -> Outcome<()> {
    let Nested {
        left, right, level, ..
    } = &config.mapping;
    let delta = added(range.delta);
    let mut dql = format!(
        "UPDATE {} node SET node.{left} = node.{left} {delta}, node.{right} = node.{right} {delta}",
        config.class
    );
    if let Some(root) = &config.mapping.root {
        let _ = write!(dql, ", node.{root} = :drid");
    }
    if let Some(level) = level {
        let delta = added(range.level);
        let _ = write!(dql, ", node.{level} = node.{level} {delta}");
    }
    let Range { first, last, .. } = range;
    let _ = write!(
        dql,
        " WHERE node.{left} >= {first} AND node.{right} <= {last}"
    );
    in_root(&mut dql, config);
    let query = manager.create_query(&dql);
    if config.mapping.root.is_some() {
        query.set_parameter("drid", target.clone(), None);
        query.set_parameter("rid", root.clone(), None);
    }
    run_now(query.execute(None, None))?;
    for node in loaded(manager, config, root)? {
        let numbers = (node.get(left)?.int(), node.get(right)?.int());
        if numbers.0 < *first || numbers.1 > *last {
            continue;
        }
        node.set_stored(left, (numbers.0 + range.delta).into())?;
        node.set_stored(right, (numbers.1 + range.delta).into())?;
        if let Some(field) = &config.mapping.root {
            node.set_stored(field, target.clone())?;
        }
        if let Some(level) = level {
            let value = node.get(level)?.int();
            node.set_stored(level, (value + range.level).into())?;
        }
    }
    Ok(())
}

/// The entities of a tree that are in memory.
fn loaded<'a>(manager: &'a Manager, config: &Config, root: &Value) -> Outcome<Vec<Entity<'a>>> {
    let class = manager.get_class_metadata(&config.class)?;
    let name = class.read().root_entity_name.clone();
    let map = manager.get_unit_of_work().get_identity_map().into_iter();
    let objects = map.filter(|(known, _)| *known == name);
    let mut found = Vec::new();
    for (_, object) in objects.flat_map(|(_, objects)| objects) {
        if manager.is_uninitialized_object(&Value::Object(Arc::clone(&object))) {
            continue;
        }
        let node = Entity::new(manager, &object)?;
        if CONFIGURATIONS.get(manager, &node.class)?.is_some()
            && same(&root_of(&node, config)?, root)
        {
            found.push(node);
        }
    }
    Ok(found)
}

/// `UnexpectedValueException`.
fn unexpected(message: String) -> Thrown {
    Thrown::new(r"Gedmo\Exception\UnexpectedValueException", message, 0)
}
