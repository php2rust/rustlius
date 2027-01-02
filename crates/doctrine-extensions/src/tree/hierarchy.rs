//! The functions that give a tree as nested arrays or as HTML.
//!
//! Upstream: gedmo/doctrine-extensions src/Tree/RepositoryUtils.php

use std::iter::Peekable;
use std::vec::IntoIter;

use php_class::prelude::*;

use super::repository::{Tree, children, identifier, invalid};

const HIERARCHY: &str = "($node = null, $direct = false, array $options = [], \
                         $includeNode = false)";

pub(super) fn declare(class: Class) -> Class {
    class
        .property("protected $childrenIndex = '__children'")
        .method("childCount($node = null, $direct = false)", child_count)
        .method(
            &format!("getNodesHierarchyQueryBuilder{HIERARCHY}"),
            builder,
        )
        .method(
            &format!("getNodesHierarchyQuery{HIERARCHY}"),
            |this, args| {
                let args: Vec<&Value> = args.iter().collect();
                this.call("getNodesHierarchyQueryBuilder", &args)?
                    .call("getQuery", &[])
            },
        )
        .method(&format!("getNodesHierarchy{HIERARCHY}"), |this, args| {
            let args: Vec<&Value> = args.iter().collect();
            this.call("getNodesHierarchyQuery", &args)?
                .call("getArrayResult", &[])
        })
        .method(&format!("childrenHierarchy{HIERARCHY}"), hierarchy)
        .method("buildTree(array $nodes, array $options = [])", build_tree)
        .method("buildTreeArray(array $nodes)", build_array)
        .method("setChildrenIndex($childrenIndex)", |this, args| {
            this.set("childrenIndex", args[0].clone())?;
            Ok(Value::Null)
        })
        .method("getChildrenIndex()", |this, _| this.get("childrenIndex"))
}

/// `childCount()`.
fn child_count(this: &Value, args: &[Value]) -> Outcome {
    let (node, is_direct) = (&args[0], &args[1]);
    if node.as_object().is_some() {
        identifier(&Tree::of(this)?.node(node)?)?;
    }
    let builder = this.call("getChildrenQueryBuilder", &[node, is_direct])?;
    // Some databases refuse an order in a query that counts.
    builder.call("resetDQLPart", &[&"orderBy".into()])?;
    let alias = builder
        .call("getRootAliases", &[])?
        .item(&0.into())?
        .text()?;
    builder.call("select", &[&format!("COUNT({alias})").into()])?;
    let count = builder
        .call("getQuery", &[])?
        .call("getSingleScalarResult", &[])?;
    Ok(count.int().into())
}

/// `getNodesHierarchyQueryBuilder()`.
fn builder(this: &Value, args: &[Value]) -> Outcome {
    let tree = Tree::of(this)?;
    let mapping = &tree.config.mapping;
    let left = Value::from(mapping.left.as_str());
    let order = match &mapping.root {
        Some(root) => PhpArray::list([root.as_str().into(), left]).into(),
        None => left,
    };
    let (node, is_direct, with_node) = (args[0].clone(), args[1].clone(), args[3].clone());
    children(this, &[node, is_direct, order, "ASC".into(), with_node])
}

/// `childrenHierarchy()`.
fn hierarchy(this: &Value, args: &[Value]) -> Outcome {
    let (node, is_direct, options) = (&args[0], &args[1], &args[2]);
    let with_node = if node.is_null() {
        true.into()
    } else {
        let tree = Tree::of(this)?;
        if let Ok(entity) = tree.node(node) {
            identifier(&entity)?;
        }
        args[3].clone()
    };
    let nodes = this.call("getNodesHierarchy", &[node, is_direct, options, &with_node])?;
    this.call("buildTree", &[&nodes, options])
}

/// `buildTreeArray()`: each entity goes below the last one with a lower level.
fn build_array(this: &Value, args: &[Value]) -> Outcome {
    let tree = Tree::of(this)?;
    let level = tree.config.mapping.level.as_deref().unwrap_or_default();
    let mut nodes = Nodes {
        waiting: args[0].pairs()?.into_iter().peekable(),
        level: level.into(),
        children: this.get("childrenIndex")?,
    };
    nodes.below(None)
}

/// The entities that do not have their place yet.
struct Nodes {
    waiting: Peekable<IntoIter<(Value, Value)>>,
    /// The name of the field with the level.
    level: Value,
    /// The key of the children.
    children: Value,
}

impl Nodes {
    /// Takes the entities with a level below `level`.
    fn below(&mut self, level: Option<i64>) -> Outcome {
        let mut found = Vec::new();
        while let Some((_, node)) = self.waiting.peek() {
            let own = node.item(&self.level)?.int();
            if level.is_some_and(|level| own <= level) {
                break;
            }
            if let Some((_, mut node)) = self.waiting.next() {
                let children = self.below(Some(own))?;
                php::assign(&mut node, &[Some(self.children.clone())], children)?;
                found.push(node);
            }
        }
        Ok(PhpArray::list(found).into())
    }
}

/// The options of `buildTree()` that make the HTML.
struct Decoration {
    root_open: Value,
    root_close: Value,
    child_open: Value,
    child_close: Value,
    node: Value,
    /// The field that an entity shows, when no function decorates it.
    field: Value,
    children: Value,
}

/// `buildTree()`.
fn build_tree(this: &Value, args: &[Value]) -> Outcome {
    let (nodes, options) = (&args[0], &args[1]);
    let nested = this.call("buildTreeArray", &[nodes])?;
    if !options.item(&"decorate".into())?.is_truthy() {
        return Ok(nested);
    }
    if !nested.is_truthy() {
        return Ok("".into());
    }
    let option = |name: &str, default: &str| {
        Outcome::Ok(match options.item(&name.into())? {
            Value::Null => default.into(),
            option => option,
        })
    };
    let tree = Tree::of(this)?;
    let node = options.item(&"nodeDecorator".into())?;
    let field = ["title", "name"]
        .into_iter()
        .find(|field| tree.class.read().has_field(field));
    if node.is_null() && field.is_none() {
        return Err(invalid("Cannot find any representation field".to_owned()));
    }
    let decoration = Decoration {
        root_open: option("rootOpen", "<ul>")?,
        root_close: option("rootClose", "</ul>")?,
        child_open: option("childOpen", "<li>")?,
        child_close: option("childClose", "</li>")?,
        node,
        field: field.map_or(Value::Null, Value::from),
        children: this.get("childrenIndex")?,
    };
    let mut html = String::new();
    decoration.write(&nested, &mut html)?;
    Ok(html.as_str().into())
}

impl Decoration {
    fn write(&self, nodes: &Value, html: &mut String) -> Outcome<()> {
        html.push_str(&part(&self.root_open, nodes)?);
        for (_, node) in nodes.pairs()? {
            html.push_str(&part(&self.child_open, &node)?);
            let text = if self.node.is_null() {
                node.item(&self.field)?
            } else {
                php::call_user_func(&[&self.node, &node])?
            };
            html.push_str(&text.text()?);
            let children = node.item(&self.children)?;
            if children.is_truthy() {
                self.write(&children, html)?;
            }
            html.push_str(&part(&self.child_close, &node)?);
        }
        html.push_str(&part(&self.root_close, nodes)?);
        Ok(())
    }
}

/// A part of the HTML: a text, or a function that makes it from `value`.
fn part(part: &Value, value: &Value) -> Outcome<String> {
    match part {
        Value::String(_) => part.text(),
        function => php::call_user_func(&[function, value])?.text(),
    }
}
