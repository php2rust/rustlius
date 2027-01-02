//! `verify()`, `recover()` and `recoverFast()`: find and correct wrong numbers
//! in a tree.
//!
//! Upstream: gedmo/doctrine-extensions src/Tree/Entity/Repository/NestedTreeRepository.php

use php_class::prelude::*;
use php2rs_doctrine_orm::query::Query;
use php2rs_doctrine_orm::query::context::{HYDRATE_ARRAY, HYDRATE_OBJECT};
use php2rs_doctrine_orm::run_now::run_now;

use super::nested::max;
use super::repository::Tree;

pub(super) fn declare(class: Class) -> Class {
    class
        .method("verify($options = [])", verify)
        .method("recover($options = [])", recover)
        .method("recoverFast(array $options = []): void", recover_fast)
}

fn options_of(options: &Value) -> Outcome<&Value> {
    match options {
        Value::Array(_) | Value::Null => Ok(options),
        _ => Err(Thrown::new("TypeError", "Argument 1 MUST be an array.", 0)),
    }
}

/// `$options[$name]`, or `$default`.
fn option(options: &Value, name: &str, default: Value) -> Outcome {
    if php::array_key_exists(&[&name.into(), &php::to_array(options)?])?.is_truthy() {
        options.item(&name.into())
    } else {
        Ok(default)
    }
}

/// `verify()`.
fn verify(this: &Value, args: &[Value]) -> Outcome {
    let only = option(options_of(&args[0])?, "treeRootNode", Value::Null)?;
    if !this.call("childCount", &[])?.is_truthy() {
        return Ok(true.into());
    }
    let tree = Tree::of(this)?;
    let mut errors = Vec::new();
    if tree.config.mapping.root.is_some() {
        for (_, root) in this.call("getRootNodes", &[])?.pairs()? {
            if only.is_null() || same(&only, &root) {
                Check::new(&tree, &root)?.run(&mut errors)?;
            }
        }
    } else {
        Check::new(&tree, &Value::Null)?.run(&mut errors)?;
    }
    if errors.is_empty() {
        return Ok(true.into());
    }
    Ok(PhpArray::list(errors.iter().map(|error| error.as_str().into())).into())
}

/// `verifyTree()`: the check of one tree.
struct Check<'a> {
    tree: &'a Tree,
    /// The identifier of the root.
    root: Value,
    /// The end of some messages.
    suffix: String,
    identifier: String,
}

impl<'a> Check<'a> {
    fn new(tree: &'a Tree, root: &Value) -> Outcome<Self> {
        let identifier = tree.class.read().get_single_identifier_field_name()?;
        let mut id = Value::Null;
        if let (Some(object), Some(field)) = (root.as_object(), &tree.config.mapping.root) {
            id = tree.class.read().get_field_value(object, field)?;
            if let Value::Object(object) = &id {
                id = tree.class.read().get_field_value(object, &identifier)?;
            }
        }
        let suffix = match root {
            Value::Null => String::new(),
            _ => format!(" on tree root: {}", id.text()?),
        };
        Ok(Self {
            tree,
            root: id,
            suffix,
            identifier,
        })
    }

    /// `SELECT $select FROM ... WHERE $conditions` in this tree.
    fn query(&self, select: &str, join: &str, conditions: &[String]) -> Query {
        let root = self.tree.config.mapping.root.as_ref();
        let in_root = root.map(|field| format!("node.{field} = :rid"));
        let conditions: Vec<&str> = (conditions.iter().chain(&in_root))
            .map(String::as_str)
            .collect();
        let class = &self.tree.config.class;
        let mut dql = format!("SELECT {select} FROM {class} node{join}");
        if !conditions.is_empty() {
            dql.push_str(" WHERE ");
            dql.push_str(&conditions.join(" AND "));
        }
        let query = self.tree.manager.create_query(&dql);
        if root.is_some() {
            query.set_parameter("rid", self.root.clone(), None);
        }
        query
    }

    fn count(&self, conditions: &[String]) -> Outcome<i64> {
        let select = format!("COUNT(node.{})", self.identifier);
        let query = self.query(&select, "", conditions);
        Ok(run_now(query.get_single_scalar_result())?.int())
    }

    fn run(&self, errors: &mut Vec<String>) -> Outcome<()> {
        let mapping = &self.tree.config.mapping;
        let (left, right) = (&mapping.left, &mapping.right);
        let suffix = &self.suffix;
        let query = self.query(&format!("MIN(node.{left})"), "", &[]);
        let first = run_now(query.get_single_scalar_result())?.int();
        let last = max(&self.tree.manager, &self.tree.config, &self.root)?;
        for index in first..=last {
            let mut condition = format!("node.{left} = {index} OR node.{right} = {index}");
            if mapping.root.is_some() {
                condition = format!("({condition})");
            }
            match self.count(&[condition])? {
                1 => {}
                0 => errors.push(format!("index [{index}], missing{suffix}")),
                _ => errors.push(format!("index [{index}], duplicate{suffix}")),
            }
        }

        let query = self.query(
            "node",
            &format!(" LEFT JOIN node.{} parent", mapping.parent),
            &[
                format!("node.{} IS NOT NULL", mapping.parent),
                format!("parent.{} IS NULL", self.identifier),
            ],
        );
        let orphans = run_now(query.get_result(HYDRATE_ARRAY))?.pairs()?;
        for (_, node) in &orphans {
            let id = node.item(&self.identifier.as_str().into())?.text()?;
            errors.push(format!("node [{id}] has missing parent{suffix}"));
        }
        // The entities of a broken association can refer to each other.
        if !orphans.is_empty() {
            return Ok(());
        }

        let query = self.query("node", "", &[format!("node.{right} < node.{left}")]);
        query.set_max_results(Some(1));
        if let Some((_, node)) = run_now(query.get_result(HYDRATE_ARRAY))?.pairs()?.first() {
            let id = node.item(&self.identifier.as_str().into())?.text()?;
            errors.push(format!("node [{id}], left is greater than right{suffix}"));
        }

        let nodes = run_now(self.query("node", "", &[]).get_result(HYDRATE_OBJECT))?;
        for (_, node) in nodes.pairs()? {
            self.node(&node, errors)?;
        }
        Ok(())
    }

    /// `$meta->getFieldValue($node, $field)`.
    fn field(&self, node: &Value, field: &str) -> Outcome {
        node.as_object().map_or(Ok(Value::Null), |node| {
            self.tree.class.read().get_field_value(node, field)
        })
    }

    /// The check of one entity.
    fn node(&self, node: &Value, errors: &mut Vec<String>) -> Outcome<()> {
        let mapping = &self.tree.config.mapping;
        let right = self.field(node, &mapping.right)?.int();
        let left = self.field(node, &mapping.left)?.int();
        let id = self.field(node, &self.identifier)?.text()?;
        let parent = self.field(node, &mapping.parent)?;
        if right == 0 || left == 0 {
            errors.push(format!("node [{id}] has invalid left or right values"));
            return Ok(());
        }
        if right == left {
            errors.push(format!("node [{id}] has identical left and right values"));
            return Ok(());
        }
        let level = match &mapping.level {
            Some(field) => Some((field, self.field(node, field)?.int())),
            None => None,
        };
        if let Some(object) = parent.as_object() {
            if self.tree.manager.is_uninitialized_object(&parent) {
                run_now(self.tree.manager.refresh(object))?;
            }
            let parent_id = self.field(&parent, &self.identifier)?.text()?;
            if left < self.field(&parent, &mapping.left)?.int() {
                errors.push(format!(
                    "node [{id}] left is less than parent`s [{parent_id}] left value"
                ));
            } else if right > self.field(&parent, &mapping.right)?.int() {
                errors.push(format!(
                    "node [{id}] right is greater than parent`s [{parent_id}] right value"
                ));
            }
            if let Some((field, level)) = level
                && level != self.field(&parent, field)?.int() + 1
            {
                errors.push(format!(
                    "node [{id}] should be on the level right after its parent`s [{parent_id}] \
                     level"
                ));
            }
            return Ok(());
        }
        if let Some((_, level)) = level
            && level != 0
        {
            errors.push(format!("node [{id}] should be on level 0, not {level}"));
        }
        let above = [
            format!("node.{} < {left}", mapping.left),
            format!("node.{} > {right}", mapping.right),
        ];
        if self.count(&above)? != 0 {
            errors.push(format!(
                "node [{id}] parent field is blank, but it has a parent"
            ));
        }
        Ok(())
    }
}

/// `recover()`.
fn recover(this: &Value, args: &[Value]) -> Outcome {
    let options = options_of(&args[0])?;
    let is_checked = !option(options, "skipVerify", false.into())?.is_truthy();
    if is_checked && same(&this.call("verify", &[])?, &true.into()) {
        return Ok(Value::Null);
    }
    let tree = Tree::of(this)?;
    let only = option(options, "treeRootNode", Value::Null)?;
    let recovery = Recovery {
        this,
        tree: &tree,
        field: option(options, "sortByField", Value::Null)?,
        direction: option(options, "sortDirection", "ASC".into())?,
    };
    let is_flushed = option(options, "flush", false.into())?.is_truthy();
    let flush = || {
        if is_flushed {
            run_now(tree.manager.flush())?;
        }
        Outcome::Ok(())
    };
    let mut count = 1;
    if tree.config.mapping.root.is_none() {
        for (_, root) in recovery.children(&Value::Null)?.pairs()? {
            recovery.number(&root, &mut count, 0)?;
            flush()?;
        }
        return Ok(Value::Null);
    }
    let roots = this.call("getRootNodes", &[&recovery.field, &recovery.direction])?;
    for (_, root) in roots.pairs()? {
        if only.is_null() || same(&only, &root) {
            count = 1;
            recovery.number(&root, &mut count, 0)?;
            flush()?;
        }
    }
    Ok(Value::Null)
}

/// Gives the entities new numbers, in the order of the options.
struct Recovery<'a> {
    this: &'a Value,
    tree: &'a Tree,
    field: Value,
    direction: Value,
}

impl Recovery<'_> {
    fn children(&self, parent: &Value) -> Outcome {
        self.this.call(
            "getChildren",
            &[parent, &true.into(), &self.field, &self.direction],
        )
    }

    fn number(&self, node: &Value, count: &mut i64, level: i64) -> Outcome<()> {
        let left = next(count);
        for (_, child) in self.children(node)?.pairs()? {
            self.number(&child, count, level + 1)?;
        }
        let right = next(count);
        let Some(object) = node.as_object() else {
            return Ok(());
        };
        let mapping = &self.tree.config.mapping;
        {
            let class = self.tree.class.read();
            class.set_field_value(object, &mapping.left, left.into())?;
            class.set_field_value(object, &mapping.right, right.into())?;
            if let Some(field) = &mapping.level {
                class.set_field_value(object, field, level.into())?;
            }
        }
        self.tree.manager.persist(object)
    }

    /// The same with queries, for the scalar row of an entity.
    fn number_fast(&self, row: &Value, count: &mut i64, level: i64) -> Outcome<()> {
        let (manager, mapping) = (&self.tree.manager, &self.tree.config.mapping);
        let class = self.tree.class.read().get_name().to_owned();
        let id = row.item(&"node_id".into())?;
        let node = run_now(manager.get_reference(&class, id.clone()))?;
        let node = node.map_or(Value::Null, Value::Object);
        let left = next(count);
        for (_, child) in self.children_rows(&node)?.pairs()? {
            self.number_fast(&child, count, level + 1)?;
        }
        let right = next(count);
        let mut dql = format!(
            "UPDATE {class} node SET node.{} = :left, node.{} = :right",
            mapping.left, mapping.right
        );
        if let Some(field) = &mapping.level {
            dql.push_str(", node.");
            dql.push_str(field);
            dql.push_str(" = :level");
        }
        dql.push_str(" WHERE node.id = :id");
        let query = manager.create_query(&dql);
        query.set_parameter("left", left, None);
        query.set_parameter("right", right, None);
        query.set_parameter("id", id, None);
        // PHP sets this one also for entities without a level.
        query.set_parameter("level", level, None);
        run_now(query.execute(None, None)).map(drop)
    }

    fn children_rows(&self, parent: &Value) -> Outcome {
        let arguments = [parent, &true.into(), &self.field, &self.direction];
        self.this
            .call("getChildrenQuery", &arguments)?
            .call("getScalarResult", &[])
    }
}

/// `$count++`.
const fn next(count: &mut i64) -> i64 {
    *count += 1;
    *count - 1
}

/// `recoverFast()`.
fn recover_fast(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let tree = Tree::of(this)?;
    let recovery = Recovery {
        this,
        tree: &tree,
        field: option(options, "sortByField", Value::Null)?,
        direction: option(options, "sortDirection", "ASC".into())?,
    };
    let has_root = tree.config.mapping.root.is_some();
    let roots = if has_root {
        this.call("getRootNodesQuery", &[&recovery.field, &recovery.direction])?
            .call("getScalarResult", &[])?
    } else {
        recovery.children_rows(&Value::Null)?
    };
    let mut count = 1;
    for (_, root) in roots.pairs()? {
        if has_root {
            count = 1;
        }
        recovery.number_fast(&root, &mut count, 0)?;
        tree.manager.clear()?;
    }
    Ok(Value::Null)
}
