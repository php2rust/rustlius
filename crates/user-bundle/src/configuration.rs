//! The configuration `sylius_user`.
//!
//! Upstream: sylius/user-bundle DependencyInjection/Configuration.php

use package_bundle::validation::{is_no_interval, is_no_string};
use resource_bundle::resource_node::{ClassNode, add_classes, add_driver};
use symfony_config::Error;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};

use crate::ALIAS;

/// The classes of a kind of user.
const USER: [ClassNode; 6] = [
    ClassNode::new("model", "Sylius\\Component\\User\\Model\\User"),
    ClassNode::new("interface", "Sylius\\Component\\User\\Model\\UserInterface"),
    ClassNode::new(
        "controller",
        "Sylius\\Bundle\\UserBundle\\Controller\\UserController",
    ),
    ClassNode::without_default("repository"),
    ClassNode::new("factory", "Sylius\\Resource\\Factory\\Factory").or_empty(),
    ClassNode::without_default("form"),
];

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new(ALIAS)?;
    let root = tree.get_root_node().add_defaults_if_not_set().children();
    add_driver(&root)?;
    let user = root
        .array_node("resources", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children()
        .array_node("user", None)?
        .add_defaults_if_not_set()
        .children();
    user.scalar_node("templates")?
        .default_value("SyliusUserBundle:User")?;
    user.scalar_node("login_tracking_interval")?
        .default_null()?;

    let resetting = add_token(&user, "resetting")?;
    resetting
        .scalar_node("ttl")?
        .default_value("P1D")?
        .validate()
        .if_true_with(is_no_interval)
        .then_invalid(
            "Invalid format for TTL \"%s\". Expected a string compatible with DateInterval.",
        )
        .end()?;
    add_token_field(&resetting, "passwordResetToken", "resetting")?;
    let verification = add_token(&user, "verification")?;
    add_token_field(&verification, "emailVerificationToken", "verification")?;
    add_classes(&user, &USER)?;
    Ok(tree)
}

/// The nodes of `token` of the node `name`.
fn add_token<P: BuilderParent + Clone>(
    user: &NodeBuilder<P>,
    name: &str,
) -> Result<NodeBuilder<impl BuilderParent + Clone + use<P>>, Error> {
    Ok(user
        .array_node(name, None)?
        .add_defaults_if_not_set()
        .children()
        .array_node("token", None)?
        .add_defaults_if_not_set()
        .children())
}

/// `length` and `field_name` of a token.
fn add_token_field<P: BuilderParent + Clone>(
    token: &NodeBuilder<P>,
    field: &str,
    kind: &str,
) -> Result<(), Error> {
    token
        .integer_node("length")?
        .default_value(64)?
        .min(1)?
        .max(255)?;
    token
        .scalar_node("field_name")?
        .default_value(field)?
        .validate()
        .if_true_with(is_no_string)
        .then_invalid(format!("Invalid {kind} token field \"%s\""))
        .end()?;
    Ok(())
}
