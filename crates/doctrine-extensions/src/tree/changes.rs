//! The functions that move, add and remove an entity of a tree.
//!
//! Upstream: gedmo/doctrine-extensions src/Tree/Entity/Repository/NestedTreeRepository.php

use std::fmt::Write as _;

use php_class::prelude::*;
use php2rs_doctrine_orm::query::Query;
use php2rs_doctrine_orm::query::context::HYDRATE_ARRAY;
use php2rs_doctrine_orm::run_now::run_now;

use super::nested::{Position, Range, has_sibling, shift, shift_range};
use super::repository::{Tree, invalid};
use super::with_strategy;
use crate::entity::Entity;

/// The functions that persist an entity at a place.
const PLACES: [(&str, Position); 4] = [
    ("FirstChild", Position::FirstChild),
    ("LastChild", Position::LastChild),
    ("NextSibling", Position::NextSibling),
    ("PrevSibling", Position::PrevSibling),
];

pub(super) fn declare(class: Class) -> Class {
    let class = PLACES.into_iter().fold(class, |class, (name, position)| {
        let is_sibling = matches!(position, Position::NextSibling | Position::PrevSibling);
        class
            .method(&format!("persistAs{name}($node)"), move |this, args| {
                persist(this, &args[0], position)
            })
            .method(
                &format!("persistAs{name}Of($node, $other)"),
                move |this, args| {
                    if is_sibling {
                        become_sibling(this, &args[0], &args[1])?;
                    } else {
                        let tree = Tree::of(this)?;
                        let parent = args[1].clone();
                        entity(&tree, &args[0])?.set(&tree.config.mapping.parent, parent)?;
                    }
                    persist(this, &args[0], position)
                },
            )
    });
    class
        .method("moveDown($node, $number = 1)", |this, args| {
            let siblings = this.call("getNextSiblings", &[&args[0]])?;
            let siblings = siblings.pairs()?.into_iter();
            let siblings = siblings.map(|(_, sibling)| sibling).collect::<Vec<_>>();
            go(this, args, &siblings, Position::NextSibling)
        })
        .method("moveUp($node, $number = 1)", |this, args| {
            let siblings = this.call("getPrevSiblings", &[&args[0]])?;
            let siblings = siblings.pairs()?.into_iter().rev();
            let siblings = siblings.map(|(_, sibling)| sibling).collect::<Vec<_>>();
            go(this, args, &siblings, Position::PrevSibling)
        })
        .method(
            "reorder($node, $sortByField = null, $direction = 'ASC', $verify = true, \
             $recursive = true)",
            reorder,
        )
        .method(
            "reorderAll($sortByField = null, $direction = 'ASC', $verify = true)",
            |this, args| {
                let [field, direction, verify] = [&args[0], &args[1], &args[2]];
                this.call("reorder", &[&Value::Null, field, direction, verify])?;
                Ok(Value::Null)
            },
        )
        .method("removeFromTree($node)", |this, args| {
            remove(&Tree::of(this)?, &args[0])?;
            Ok(Value::Null)
        })
}

/// An entity of any class.
fn entity<'a>(tree: &'a Tree, node: &Value) -> Outcome<Entity<'a>> {
    let node = node.as_object().ok_or_else(|| {
        invalid("Node to persist must be available as first argument.".to_owned())
    })?;
    Entity::new(&tree.manager, node)
}

/// The start of `persistAsNextSiblingOf()`: the entity gets the parent of its
/// sibling.
fn become_sibling(this: &Value, node: &Value, sibling: &Value) -> Outcome<()> {
    let tree = Tree::of(this)?;
    let mapping = &tree.config.mapping;
    let Some(object) = sibling.as_object() else {
        return Err(invalid(
            "If \"Of\" is specified you must provide parent or sibling as the second argument."
                .to_owned(),
        ));
    };
    let parent = Entity::new(&tree.manager, object)?.get(&mapping.parent)?;
    if parent.is_null() && mapping.root.is_some() {
        return Err(Thrown::new(
            r"Gedmo\Exception\UnexpectedValueException",
            "Cannot persist sibling for a root node, tree operation is not possible",
            0,
        ));
    }
    if php::method_exists(&[node, &"setSibling".into()])?.is_truthy() {
        node.call("setSibling", &[sibling])?;
    } else if node.as_object().is_some_and(has_sibling) {
        node.set("sibling", sibling.clone())?;
    } else if let Some(node) = node.as_object() {
        with_strategy(&tree.manager, |strategy| {
            strategy.set_sibling(node, object);
            Ok(())
        })?;
    }
    entity(&tree, node)?.set(&mapping.parent, parent)
}

/// The end of each `persistAs...()`.
fn persist(this: &Value, node: &Value, position: Position) -> Outcome {
    let tree = Tree::of(this)?;
    let entity = entity(&tree, node)?;
    // The change starts the update.
    entity.set(&tree.config.mapping.left, 0.into())?;
    with_strategy(&tree.manager, |strategy| {
        strategy.set_node_position(&entity.object, position);
        Ok(())
    })?;
    tree.manager.persist(&entity.object)?;
    Ok(this.clone())
}

/// Moves `$node` next to the sibling that `$number` tells.
fn go(this: &Value, args: &[Value], siblings: &[Value], position: Position) -> Outcome {
    let tree = Tree::of(this)?;
    let node = tree.node(&args[0])?;
    if siblings.is_empty() {
        return Ok(false.into());
    }
    let number = match &args[1] {
        Value::Bool(true) => siblings.len(),
        number => usize::try_from(number.int())
            .unwrap_or(0)
            .min(siblings.len()),
    };
    let sibling = number.checked_sub(1).map(|index| siblings[index].clone());
    with_strategy(&tree.manager, |strategy| {
        strategy.update_node(
            &node,
            &tree.config,
            &sibling.unwrap_or(Value::Null),
            position,
        )
    })?;
    Ok(true.into())
}

/// `reorder()`.
fn reorder(this: &Value, args: &[Value]) -> Outcome {
    let [node, field, direction, verify, recursive] =
        [&args[0], &args[1], &args[2], &args[3], &args[4]];
    let tree = Tree::of(this)?;
    if !node.is_null() {
        tree.node(node)?;
    }
    if verify.is_truthy() && matches!(this.call("verify", &[])?, Value::Array(_)) {
        return Ok(Value::Null);
    }
    let mapping = &tree.config.mapping;
    let children = this.call("children", &[node, &true.into(), field, direction])?;
    for (_, child) in children.pairs()? {
        let entity = tree.node(&child)?;
        let right = entity.get(&mapping.right)?.int();
        let left = entity.get(&mapping.left)?.int();
        this.call("moveDown", &[&child, &true.into()])?;
        if recursive.is_truthy() && left != right - 1 {
            this.call("reorder", &[&child, field, direction, &false.into()])?;
        }
    }
    Ok(Value::Null)
}

/// `removeFromTree()`: the children of the entity go to its parent, or become
/// the top of their own trees.
fn remove(tree: &Tree, node: &Value) -> Outcome<()> {
    let node = tree.node(node)?;
    let mapping = &tree.config.mapping;
    let right = node.get(&mapping.right)?.int();
    let left = node.get(&mapping.left)?.int();
    let root = match &mapping.root {
        Some(field) => node.get(field)?,
        None => Value::Null,
    };
    if right == left + 1 {
        remove_single(tree, &node)?;
        return shift(&tree.manager, &tree.config, right, -2, &root);
    }
    run_now(tree.manager.begin_transaction())?;
    let removed = remove_branch(tree, &node, left, right, &root)
        .and_then(|()| run_now(tree.manager.commit()));
    removed.or_else(|error| {
        tree.manager.close();
        run_now(tree.manager.rollback())?;
        let code = error.code;
        Err(Thrown::new(
            r"Gedmo\Exception\RuntimeException",
            "Transaction failed",
            code,
        )
        .append_previous(error))
    })
}

/// The steps of `removeFromTree()` in the transaction.
fn remove_branch(
    tree: &Tree,
    node: &Entity<'_>,
    left: i64,
    right: i64,
    root: &Value,
) -> Outcome<()> {
    let (mapping, class) = (&tree.config.mapping, &tree.config.class);
    let parent = node.get(&mapping.parent)?;
    let parent = match parent.as_object() {
        Some(parent) => Entity::new(&tree.manager, parent)?.identifier()?,
        None => Value::Null,
    };
    let identifier = node.identifier()?;
    let Some(root_field) = mapping.root.as_ref().filter(|_| parent.is_null()) else {
        let mut dql = format!(
            "UPDATE {class} node SET node.{0} = :pid WHERE node.{0} = :rpid",
            mapping.parent
        );
        if let Some(field) = &mapping.root {
            let _ = write!(dql, " AND node.{field} = :rid");
        }
        let query = tree.manager.create_query(&dql);
        query.set_parameter("pid", parent, None);
        query.set_parameter("rpid", identifier, None);
        if mapping.root.is_some() {
            query.set_parameter("rid", root.clone(), None);
        }
        run_now(query.execute(None, None))?;
        close_place(tree, (left, right), -1, root)?;
        return remove_single(tree, node);
    };
    let field = tree.class.read().get_single_identifier_field_name()?;
    let children = tree.manager.create_query(&format!(
        "SELECT node.{field}, node.{}, node.{} FROM {class} node WHERE node.{} = :pid",
        mapping.left, mapping.right, mapping.parent
    ));
    children.set_parameter("pid", identifier.clone(), None);
    for (_, child) in run_now(children.get_result(HYDRATE_ARRAY))?.pairs()? {
        let left = child.item(&mapping.left.as_str().into())?.int();
        let right = child.item(&mapping.right.as_str().into())?.int();
        let root = child.item(&field.as_str().into())?;
        // The branch becomes a tree.
        let query = tree.manager.create_query(&format!(
            "UPDATE {class} node SET node.{root_field} = :rid WHERE node.{root_field} = :rpid \
             AND node.{} >= {left} AND node.{} <= {right}",
            mapping.left, mapping.right
        ));
        query.set_parameter("rid", root.clone(), None);
        query.set_parameter("rpid", identifier.clone(), None);
        run_now(query.execute(None, None))?;
        // Its top has no parent.
        let query = tree.manager.create_query(&format!(
            "UPDATE {class} node SET node.{0} = :pid WHERE node.{0} = :rpid \
             AND node.{root_field} = :rid",
            mapping.parent
        ));
        query.set_parameter("pid", Value::Null, None);
        query.set_parameter("rpid", identifier.clone(), None);
        query.set_parameter("rid", root.clone(), None);
        run_now(query.execute(None, None))?;
        close_place(tree, (left, right), 1 - left, &root)?;
    }
    remove_single(tree, node)
}

/// Moves a branch by `delta` and one level up, and closes the place of the
/// entity that was above it.
fn close_place(tree: &Tree, (first, last): (i64, i64), delta: i64, root: &Value) -> Outcome<()> {
    let range = Range {
        first,
        last,
        delta,
        level: -1,
    };
    shift_range(&tree.manager, &tree.config, &range, root, root)?;
    shift(&tree.manager, &tree.config, last, -2, root)
}

/// `removeSingle()`: deletes only this entity, not its branch.
fn remove_single(tree: &Tree, node: &Entity<'_>) -> Outcome<()> {
    let (mapping, class) = (&tree.config.mapping, &tree.config.class);
    let field = tree.class.read().get_single_identifier_field_name()?;
    let identifier = node.identifier()?;
    let run = |query: Query| {
        query.set_parameter("id", identifier.clone(), None);
        run_now(query.execute(None, None)).map(drop)
    };
    run(tree.manager.create_query(&format!(
        "UPDATE {class} node SET node.{} = 0, node.{} = 0 WHERE node.{field} = :id",
        mapping.left, mapping.right
    )))?;
    run(tree
        .manager
        .create_query(&format!("DELETE {class} node WHERE node.{field} = :id")))?;
    node.unit().remove_from_identity_map(&node.object).map(drop)
}
