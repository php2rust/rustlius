//! The queries that read a tree: a branch, a path, the top entities, the
//! leaves and the neighbours.
//!
//! The functions that change or repair a tree are in `changes` and `repair`,
//! and those that give it as nested arrays in `hierarchy`.
//!
//! Upstream: gedmo/doctrine-extensions src/Tree/Entity/Repository/NestedTreeRepository.php

use std::sync::Arc;

use php_class::prelude::*;
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::mapping::ClassMetadata;
use symfony_doctrine_bridge::form::values::ObjectManagerObject;

use super::mapping::{CONFIGURATIONS, Nested};
use super::{changes, hierarchy, repair};
use crate::entity::Entity;
use crate::mapping::Configuration;

const CLASS: &str = r"Gedmo\Tree\Entity\Repository\NestedTreeRepository";

const CHILDREN: &str = "($node = null, $direct = false, $sortByField = null, $direction = 'ASC', \
                        $includeNode = false)";
const LEAVES: &str = "($root = null, $sortByField = null, $direction = 'ASC')";
const ROOTS: &str = "($sortByField = null, $direction = 'asc')";
const PATH: &str = "($node, array $options = [])";
const SIBLINGS: &str = "($node, $includeSelf = false)";

/// What makes the query builder of a function.
type Build = fn(&Value, &[Value]) -> Outcome;

pub(crate) fn declare() {
    let class = Class::new(CLASS).extends(r"Doctrine\ORM\EntityRepository");
    // Each query has a function for its builder, its query and its result.
    let queries: [(&str, &str, Build); 7] = [
        ("getRootNodes", ROOTS, root_nodes),
        ("getPath", PATH, path),
        ("children", CHILDREN, children),
        ("getChildren", CHILDREN, children),
        ("getLeafs", LEAVES, leaves),
        ("getNextSiblings", SIBLINGS, next_siblings),
        ("getPrevSiblings", SIBLINGS, previous_siblings),
    ];
    let class = queries
        .into_iter()
        .fold(class, |class, (name, parameters, build)| {
            class
                .method(&format!("{name}QueryBuilder{parameters}"), build)
                .method(&format!("{name}Query{parameters}"), move |this, args| {
                    build(this, args)?.call("getQuery", &[])
                })
                .method(&format!("{name}{parameters}"), move |this, args| {
                    build(this, args)?
                        .call("getQuery", &[])?
                        .call("getResult", &[])
                })
        })
        .method(
            "getPathAsString(object $node, array $options = []): string",
            path_as_string,
        );
    repair::declare(changes::declare(hierarchy::declare(class))).register();
}

/// The entity class of a repository.
pub(super) struct Tree {
    pub manager: Arc<dyn EntityManagerInterface>,
    pub class: Arc<ClassMetadata>,
    pub config: Arc<Configuration<Nested>>,
}

impl Tree {
    pub fn of(this: &Value) -> Outcome<Self> {
        let manager = ObjectManagerObject::entity_manager_of(&this.call("getEntityManager", &[])?)
            .ok_or_else(|| Thrown::new("Error", "The repository has no entity manager", 0))?;
        let class = manager.get_class_metadata(&this.call("getClassName", &[])?.text()?)?;
        let config = CONFIGURATIONS.get(&manager, &class)?.ok_or_else(|| {
            invalid("This repository can be attached only to ORM nested tree listener".to_owned())
        })?;
        Ok(Self {
            manager,
            class,
            config,
        })
    }

    /// `SELECT node FROM ...`.
    fn builder(&self, this: &Value) -> Outcome {
        this.call("getEntityManager", &[])?
            .call("createQueryBuilder", &[])?
            .call("select", &[&"node".into()])?
            .call(
                "from",
                &[&self.config.class.as_str().into(), &"node".into()],
            )
    }

    /// The entity `node`, which must be one of this repository.
    pub fn node(&self, node: &Value) -> Outcome<Entity<'_>> {
        let name = self.class.read().get_name().to_owned();
        match node.as_object().filter(|_| node.is_a(&name)) {
            Some(object) => Entity::new(&self.manager, object),
            None => Err(invalid("Node is not related to this repository".to_owned())),
        }
    }

    /// Whether a query can sort by `field`.
    fn is_sortable(&self, field: &str) -> bool {
        let class = self.class.read();
        class.has_field(field) || class.is_single_valued_association(field)
    }
}

/// The identifier of `node`.
pub(super) fn identifier(node: &Entity<'_>) -> Outcome {
    let field = node.class.read().get_single_identifier_field_name()?;
    let identifier = node.get(&field)?;
    if identifier.is_null() {
        return Err(invalid("Node is not managed by UnitOfWork".to_owned()));
    }
    Ok(identifier)
}

pub(super) fn invalid(message: String) -> Thrown {
    Thrown::new(r"Gedmo\Exception\InvalidArgumentException", message, 0)
}

fn add(builder: &Value, method: &str, arguments: &[&str]) -> Outcome<()> {
    let arguments: Vec<Value> = arguments.iter().map(|&text| text.into()).collect();
    builder
        .call(method, &arguments.iter().collect::<Vec<_>>())
        .map(drop)
}

/// Takes only the entities in the tree of `node`.
fn in_root(builder: &Value, config: &Nested, node: &Entity<'_>) -> Outcome<()> {
    let Some(root) = &config.root else {
        return Ok(());
    };
    add(builder, "andWhere", &[&format!("node.{root} = :rid")])?;
    builder
        .call("setParameter", &[&"rid".into(), &node.get(root)?])
        .map(drop)
}

/// `getRootNodes()`.
fn root_nodes(this: &Value, args: &[Value]) -> Outcome {
    let (fields, directions) = (&args[0], &args[1]);
    let tree = Tree::of(this)?;
    let config = &tree.config.mapping;
    let builder = tree.builder(this)?;
    let condition = format!("node.{} IS NULL", config.parent);
    add(&builder, "where", &[&condition])?;
    if fields.is_null() {
        add(
            &builder,
            "orderBy",
            &[&format!("node.{}", config.left), "ASC"],
        )?;
        return Ok(builder);
    }
    let directions = php::to_array(directions)?;
    for (key, field) in php::to_array(fields)?.pairs()? {
        let field = field.text()?;
        if tree.is_sortable(&field) {
            let direction = match directions.item(&key)? {
                Value::Null => "asc".to_owned(),
                direction => direction.text()?,
            };
            let is_ascending = direction.eq_ignore_ascii_case("asc");
            let direction = if is_ascending { "asc" } else { "desc" };
            add(
                &builder,
                "addOrderBy",
                &[&format!("node.{field}"), direction],
            )?;
        }
    }
    Ok(builder)
}

/// `getPath()`.
fn path(this: &Value, args: &[Value]) -> Outcome {
    let tree = Tree::of(this)?;
    let node = tree.node(&args[0])?;
    identifier(&node)?;
    let option = args[1].item(&"includeNode".into())?;
    let or_equal = if option.is_null() || option.is_truthy() {
        "="
    } else {
        ""
    };
    let config = &tree.config.mapping;
    let builder = tree.builder(this)?;
    for (method, field, sign) in [
        ("where", &config.left, "<"),
        ("andWhere", &config.right, ">"),
    ] {
        let condition = format!("node.{field} {sign}{or_equal} {}", node.get(field)?.text()?);
        add(&builder, method, &[&condition])?;
    }
    in_root(&builder, config, &node)?;
    add(
        &builder,
        "orderBy",
        &[&format!("node.{}", config.left), "ASC"],
    )?;
    Ok(builder)
}

/// `getPathAsString()`.
fn path_as_string(this: &Value, args: &[Value]) -> Outcome {
    let (node, options) = (&args[0], &args[1]);
    let option = |name: &str, default: &str| match options.item(&name.into())? {
        Value::Null => Outcome::Ok(Value::from(default)),
        value => Ok(value),
    };
    let separator = option("separator", " > ")?.text()?;
    let method = option("stringMethod", "__toString")?;
    if !matches!(method, Value::String(_)) {
        return Err(invalid(format!(
            "\"stringMethod\" option passed in argument 2 to {CLASS}::getPathAsString must be a \
             valid string."
        )));
    }
    let names = php::method_exists(&[node, &method])?;
    let method = method.text()?;
    if !names.is_truthy() {
        let class = node.as_object().map_or("null", |node| node.class());
        return Err(invalid(format!(
            "{class} must implement method \"{method}\"."
        )));
    }
    let found = this.call("getPath", &[node, options])?;
    let names = found.pairs()?.into_iter();
    let names = names.map(|(_, node)| node.call(&method, &[])?.text());
    Ok(names.collect::<Outcome<Vec<_>>>()?.join(&separator).into())
}

/// `children()`.
pub(super) fn children(this: &Value, args: &[Value]) -> Outcome {
    let (node, is_direct) = (&args[0], args[1].is_truthy());
    let tree = Tree::of(this)?;
    let config = &tree.config.mapping;
    let builder = tree.builder(this)?;
    if !node.is_null() {
        below(&builder, &tree, node, is_direct, args[4].is_truthy())?;
    } else if is_direct {
        let condition = format!("node.{} IS NULL", config.parent);
        add(&builder, "where", &[&condition])?;
    }
    sort(&builder, &tree, &args[2], &args[3])?;
    Ok(builder)
}

/// Takes only the children of `node`, or the whole branch below it.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the parameters of the function in PHP"
)]
fn below(
    builder: &Value,
    tree: &Tree,
    node: &Value,
    is_direct: bool,
    with_node: bool,
) -> Outcome<()> {
    let config = &tree.config.mapping;
    // Here, PHP does not take the exception of the package.
    let entity = tree
        .node(node)
        .map_err(|error| Thrown::new("InvalidArgumentException", error.message, 0))?;
    let identifier = identifier(&entity)?;
    let mut conditions = Vec::new();
    if is_direct {
        conditions.push(format!("node.{} = :pid", config.parent));
        builder.call("setParameter", &[&"pid".into(), &identifier])?;
    } else {
        let (left, right) = (entity.get(&config.left)?, entity.get(&config.right)?);
        if left.is_truthy() && right.is_truthy() {
            conditions.push(format!("node.{} < {}", config.right, right.text()?));
            conditions.push(format!("node.{} > {}", config.left, left.text()?));
        }
    }
    if let Some(root) = &config.root {
        conditions.push(format!("node.{root} = :rid"));
        builder.call("setParameter", &[&"rid".into(), &entity.get(root)?])?;
    }
    if with_node {
        let field = tree.class.read().get_single_identifier_field_name()?;
        let all = conditions.join(" AND ");
        conditions = vec![format!("({all}) OR node.{field} = :rootNode")];
        builder.call("setParameter", &[&"rootNode".into(), node])?;
    }
    for condition in &conditions {
        add(builder, "andWhere", &[condition])?;
    }
    Ok(())
}

/// The order of `children()`: one field, a list of fields, or the order of
/// the tree.
fn sort(builder: &Value, tree: &Tree, fields: &Value, directions: &Value) -> Outcome<()> {
    if !fields.is_truthy() {
        let left = format!("node.{}", tree.config.mapping.left);
        return add(builder, "orderBy", &[&left, "ASC"]);
    }
    for (key, field) in php::to_array(fields)?.pairs()? {
        let field = field.text()?;
        let direction = match directions {
            Value::Array(_) => match directions.item(&key)? {
                Value::Null => "asc".to_owned(),
                direction => direction.text()?,
            },
            direction => direction.text()?,
        };
        if !tree.is_sortable(&field) || !is_direction(&direction) {
            return Err(invalid(format!(
                "Invalid sort options specified: field - {field}, direction - {direction}"
            )));
        }
        add(
            builder,
            "addOrderBy",
            &[&format!("node.{field}"), &direction],
        )?;
    }
    Ok(())
}

fn is_direction(direction: &str) -> bool {
    direction.eq_ignore_ascii_case("asc") || direction.eq_ignore_ascii_case("desc")
}

/// `getLeafs()`.
fn leaves(this: &Value, args: &[Value]) -> Outcome {
    let (root, field, direction) = (&args[0], &args[1], &args[2]);
    let tree = Tree::of(this)?;
    let config = &tree.config.mapping;
    if config.root.is_some() && root.is_null() {
        return Err(invalid(
            "If tree has root, getLeafs method requires any node of this tree".to_owned(),
        ));
    }
    let builder = tree.builder(this)?;
    let condition = format!("node.{} = 1 + node.{}", config.right, config.left);
    add(&builder, "where", &[&condition])?;
    if let Some(of_root) = &config.root {
        let node = tree.node(root)?;
        if !node.get(of_root)?.is_truthy() {
            return Err(invalid("Root node must be managed".to_owned()));
        }
        in_root(&builder, config, &node)?;
    }
    if field.is_truthy() {
        let (field, direction) = (field.text()?, direction.text()?);
        if !tree.class.read().has_field(&field) || !is_direction(&direction) {
            return Err(invalid(format!(
                "Invalid sort options specified: field - {field}, direction - {direction}"
            )));
        }
        add(&builder, "orderBy", &[&format!("node.{field}"), &direction])?;
        return Ok(builder);
    }
    for field in config.root.iter().chain([&config.left]) {
        add(&builder, "addOrderBy", &[&format!("node.{field}"), "ASC"])?;
    }
    Ok(builder)
}

/// `getNextSiblings()`.
fn next_siblings(this: &Value, args: &[Value]) -> Outcome {
    siblings(this, args, ">")
}

/// `getPrevSiblings()`.
fn previous_siblings(this: &Value, args: &[Value]) -> Outcome {
    siblings(this, args, "<")
}

/// The entities with the same parent, on the side that `sign` tells.
fn siblings(this: &Value, args: &[Value], sign: &str) -> Outcome {
    let tree = Tree::of(this)?;
    let node = tree.node(&args[0])?;
    identifier(&node)?;
    let config = &tree.config.mapping;
    let builder = tree.builder(this)?;
    let or_equal = if args[1].is_truthy() { "=" } else { "" };
    let left = format!("node.{}", config.left);
    let number = node.get(&config.left)?.text()?;
    add(
        &builder,
        "where",
        &[&format!("{left} {sign}{or_equal} {number}")],
    )?;
    add(&builder, "orderBy", &[&left, "ASC"])?;
    let parent = node.get(&config.parent)?;
    if let Some(object) = parent.as_object() {
        let identifier = identifier(&Entity::new(&tree.manager, object)?)?;
        let condition = format!("node.{} = :pid", config.parent);
        add(&builder, "andWhere", &[&condition])?;
        builder.call("setParameter", &[&"pid".into(), &identifier])?;
        return Ok(builder);
    }
    if let Some(root) = &config.root {
        add(&builder, "andWhere", &[&format!("node.{root} = :root")])?;
        builder.call("setParameter", &[&"root".into(), &node.get(root)?])?;
    }
    let condition = format!("node.{} IS NULL", config.parent);
    add(&builder, "andWhere", &[&condition])?;
    Ok(builder)
}
