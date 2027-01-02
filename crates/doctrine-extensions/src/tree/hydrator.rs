//! `TreeObjectHydrator`: a query gives only the top entities of a tree; the
//! others are in their collections of children, without more queries.
//!
//! Upstream: gedmo/doctrine-extensions src/Tree/Hydrator/ORM/TreeObjectHydrator.php

use std::collections::HashMap;
use std::sync::Arc;

use php_class::{Outcome, Php as _, collection};
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::internal::hydration::{
    AbstractHydrator, BuiltInHydrator, HydrationContext, register_hydrator_class,
};
use php2rs_doctrine_orm::query::context::HYDRATE_OBJECT;

use super::mapping::CONFIGURATIONS;

/// The name of the class.
pub const CLASS: &str = r"Gedmo\Tree\Hydrator\ORM\TreeObjectHydrator";

/// Gives the hydrator to a class, for the hydration modes of an application
/// that name it. A class that extends the one of the package has this too.
pub fn register(class: &'static str) {
    register_hydrator_class(
        class,
        Arc::new(move |_| Box::new(TreeObjectHydrator { class })),
    );
}

struct TreeObjectHydrator {
    class: &'static str,
}

impl AbstractHydrator for TreeObjectHydrator {
    fn class(&self) -> &str {
        self.class
    }

    fn hydrate_all_data(&mut self, context: &mut HydrationContext<'_, '_>) -> Outcome {
        let mut parent = BuiltInHydrator::new(HYDRATE_OBJECT)
            .ok_or_else(|| Thrown::new("Error", "The object hydrator is missing", 0))?;
        let nodes = parent.hydrate_all_data(context)?;
        let found = nodes.pairs()?;
        let Some((_, first)) = found.first() else {
            return Ok(nodes);
        };
        let tree = Tree::of(&context.em, first)?;
        tree.nest(&found.into_iter().map(|(_, node)| node).collect::<Vec<_>>())
    }
}

/// The names of the fields that make the tree.
struct Tree<'a> {
    manager: &'a Arc<dyn EntityManagerInterface>,
    identifier: String,
    parent: String,
    children: String,
}

impl<'a> Tree<'a> {
    fn of(manager: &'a Arc<dyn EntityManagerInterface>, node: &Value) -> Outcome<Self> {
        let class = node.as_object().map_or("", |node| node.class());
        let root = manager.get_class_metadata(class)?;
        let root = root.read().root_entity_name.clone();
        let metadata = manager.get_class_metadata(&root)?;
        let config = CONFIGURATIONS.get(manager, &metadata)?;
        let parent = config.map(|config| config.mapping.parent.clone());
        let parent = parent.ok_or_else(|| {
            invalid("The `parent` property is required for the TreeHydrator to work")
        })?;
        let metadata = metadata.read();
        // Only the inverse side of an association has `mappedBy`.
        let children = metadata
            .association_mappings
            .iter()
            .find(|(_, mapping)| mapping.mapped_by.as_deref() == Some(parent.as_str()))
            .map(|(name, _)| name);
        let children = children.ok_or_else(|| {
            invalid(
                "The children property could not found. It is identified through the `mappedBy` \
                 annotation to your parent property.",
            )
        })?;
        Ok(Self {
            manager,
            identifier: metadata.get_single_identifier_field_name()?,
            parent,
            children: children.to_owned(),
        })
    }

    /// `getPropertyValue()`.
    fn field(&self, node: &Value, field: &str) -> Outcome {
        let Some(object) = node.as_object() else {
            return Ok(Value::Null);
        };
        let class = self.manager.get_class_metadata(object.class())?;
        let class = class.read();
        class.get_field_value(object, field)
    }

    /// The identifier of `node` as the key of an array.
    fn key(&self, node: &Value) -> Outcome<String> {
        self.field(node, &self.identifier)?.text()
    }

    /// Puts the entities into the collections of their parents. Gives those
    /// whose parent is not in `nodes`.
    fn nest(&self, nodes: &[Value]) -> Outcome {
        let mut children: HashMap<String, Vec<Value>> = HashMap::new();
        let mut keys = Vec::new();
        let mut parents = Vec::new();
        for node in nodes {
            keys.push(self.key(node)?);
            let parent = match self.field(node, &self.parent)? {
                Value::Null => None,
                parent => Some(self.key(&parent)?),
            };
            if let Some(parent) = &parent {
                children
                    .entry(parent.clone())
                    .or_default()
                    .push(node.clone());
            }
            parents.push(parent);
        }
        for (node, key) in nodes.iter().zip(&keys) {
            self.fill(node, children.get(key))?;
        }
        let is_top =
            |parent: &Option<String>| parent.as_ref().is_none_or(|parent| !keys.contains(parent));
        let roots = nodes.iter().zip(&parents);
        let roots = roots.filter(|(_, parent)| is_top(parent));
        Ok(PhpArray::list(roots.map(|(node, _)| node.clone())).into())
    }

    /// Makes `children` the content of the collection of `node`. Without
    /// children the collection counts as loaded.
    fn fill(&self, node: &Value, children: Option<&Vec<Value>>) -> Outcome<()> {
        let mut own = self.field(node, &self.children)?;
        if own.is_null()
            && let Some(object) = node.as_object()
        {
            own = collection::empty();
            let class = self.manager.get_class_metadata(object.class())?;
            class
                .read()
                .set_field_value(object, &self.children, own.clone())?;
        }
        if own.is_a(r"Doctrine\ORM\PersistentCollection")
            && !own.call("isInitialized", &[])?.is_truthy()
        {
            own.call("setInitialized", &[&true.into()])?;
        }
        if let Some(children) = children {
            own.call("clear", &[])?;
            for child in children {
                own.call("add", &[child])?;
            }
        }
        Ok(())
    }
}

fn invalid(message: &str) -> Thrown {
    Thrown::new(r"Gedmo\Exception\InvalidMappingException", message, 0)
}
