//! The configuration `sylius_mailer`.
//!
//! Upstream: sylius/mailer-bundle DependencyInjection/Configuration.php

use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_mailer")?;
    let root = tree.get_root_node().children();
    root.scalar_node("sender_adapter")?;
    root.scalar_node("renderer_adapter")?;
    let sender = root
        .array_node("sender", None)?
        .add_defaults_if_not_set()
        .children();
    sender
        .scalar_node("name")?
        .default_value("Example.com Store")?;
    sender
        .scalar_node("address")?
        .default_value("no-reply@example.com")?;
    let email = root
        .array_node("emails", None)?
        .use_attribute_as_key("code", true)
        .array_prototype()?
        .children();
    email.scalar_node("subject")?.set_deprecated(
        "sylius/mailer-bundle",
        "1.5",
        "The \"subject\" option is deprecated since SyliusMailerBundle 1.5",
    );
    email.scalar_node("template")?.cannot_be_empty()?;
    email.boolean_node("enabled")?.default_true()?;
    let sender = email.array_node("sender", None)?.children();
    sender.scalar_node("name")?;
    sender.scalar_node("address")?;
    root.array_node("templates", None)?
        .set_deprecated(
            "sylius/mailer-bundle",
            "1.6",
            "The \"templates\" option is deprecated",
        )
        .use_attribute_as_key("name", true)
        .scalar_prototype()?;
    Ok(tree)
}
