//! The configuration node of a resource, which each bundle with
//! resources has in its `Configuration`: the classes of its model,
//! controller, repository, factory and form, and those of its
//! translation.
//!
//! Upstream: none (the same lines are in each Configuration.php)

use symfony_config::Error;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};

use crate::driver::DOCTRINE_ORM;

/// One class of a resource: a scalar node.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the options of a config node"
)]
pub struct ClassNode {
    name: &'static str,
    default: Option<&'static str>,
    is_null: bool,
    is_required: bool,
    can_be_empty: bool,
}

impl ClassNode {
    /// `->scalarNode($name)->defaultValue($class)->cannotBeEmpty()`.
    pub const fn new(name: &'static str, class: &'static str) -> Self {
        Self {
            name,
            default: Some(class),
            is_null: false,
            is_required: false,
            can_be_empty: false,
        }
    }

    /// `->scalarNode($name)->cannotBeEmpty()`.
    pub const fn without_default(name: &'static str) -> Self {
        Self {
            name,
            default: None,
            is_null: false,
            is_required: false,
            can_be_empty: false,
        }
    }

    /// `->defaultNull()`.
    #[must_use]
    pub const fn null(mut self) -> Self {
        self.is_null = true;
        self
    }

    /// `->isRequired()`.
    #[must_use]
    pub const fn required(mut self) -> Self {
        self.is_required = true;
        self
    }

    /// Without `->cannotBeEmpty()`.
    #[must_use]
    pub const fn or_empty(mut self) -> Self {
        self.can_be_empty = true;
        self
    }
}

/// A resource of a bundle and its default classes.
#[derive(Clone, Copy, Debug)]
pub struct ResourceNode {
    /// The name of the resource.
    pub name: &'static str,
    /// Its classes.
    pub classes: &'static [ClassNode],
    /// The classes of its translation, when it has one.
    pub translation: Option<&'static [ClassNode]>,
}

impl ResourceNode {
    /// A resource without a translation.
    pub const fn new(name: &'static str, classes: &'static [ClassNode]) -> Self {
        Self {
            name,
            classes,
            translation: None,
        }
    }

    /// The resource has a translation with these classes.
    #[must_use]
    pub const fn translation(mut self, classes: &'static [ClassNode]) -> Self {
        self.translation = Some(classes);
        self
    }
}

/// One scalar node for each class.
pub fn add_class_nodes<P: BuilderParent + Clone>(
    parent: &NodeBuilder<P>,
    classes: &[ClassNode],
) -> Result<(), Error> {
    for class in classes {
        let node = parent.scalar_node(class.name)?;
        if class.is_required {
            node.is_required()?;
        }
        if class.is_null {
            node.default_null()?;
        }
        if let Some(default) = class.default {
            node.default_value(default)?;
        }
        if !class.can_be_empty {
            node.cannot_be_empty()?;
        }
    }
    Ok(())
}

/// `->arrayNode('classes')` with its defaults.
pub fn add_classes<P: BuilderParent + Clone>(
    parent: &NodeBuilder<P>,
    classes: &[ClassNode],
) -> Result<(), Error> {
    let children = parent
        .array_node("classes", None)?
        .add_defaults_if_not_set()
        .children();
    add_class_nodes(&children, classes)
}

/// The nodes of `resources` in `parent`.
pub fn add_resources<P: BuilderParent + Clone>(
    parent: &NodeBuilder<P>,
    resources: &[ResourceNode],
) -> Result<(), Error> {
    for resource in resources {
        let children = parent
            .array_node(resource.name, None)?
            .add_defaults_if_not_set()
            .children();
        add_classes(&children, resource.classes)?;
        if let Some(classes) = resource.translation {
            let translation = children
                .array_node("translation", None)?
                .add_defaults_if_not_set()
                .children();
            add_classes(&translation, classes)?;
        }
    }
    Ok(())
}

/// `->scalarNode('driver')` with its default.
pub fn add_driver<P: BuilderParent + Clone>(parent: &NodeBuilder<P>) -> Result<(), Error> {
    parent.scalar_node("driver")?.default_value(DOCTRINE_ORM)?;
    Ok(())
}

/// `->arrayNode('resources')` with the default classes of each resource.
pub fn add_resources_section<P: BuilderParent + Clone>(
    parent: &NodeBuilder<P>,
    resources: &[ResourceNode],
) -> Result<(), Error> {
    let children = parent
        .array_node("resources", None)?
        .add_defaults_if_not_set()
        .children();
    add_resources(&children, resources)
}

/// The tree `name` with the nodes `driver` and `resources`.
pub fn resources_tree(name: &str, resources: &[ResourceNode]) -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new(name)?;
    let children = tree.get_root_node().add_defaults_if_not_set().children();
    add_driver(&children)?;
    add_resources_section(&children, resources)?;
    Ok(tree)
}

/// The node `name` with `validation_groups`: a list of groups for each
/// type.
pub fn add_validation_groups<P: BuilderParent + Clone>(
    parent: &NodeBuilder<P>,
    name: &str,
) -> Result<(), Error> {
    parent
        .array_node(name, None)?
        .add_defaults_if_not_set()
        .children()
        .array_node("validation_groups", None)?
        .use_attribute_as_key("name", true)
        .variable_prototype()?;
    Ok(())
}
