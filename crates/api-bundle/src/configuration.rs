//! The configuration `sylius_api`.
//!
//! PHP also refuses a `principal` that is not a class of the program.
//! The port has no list of these classes here, so it does not.
//!
//! Upstream: sylius/api-bundle DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error;
use symfony_config::definition::builder::{ArrayNodeDefinition, NodeBuilder, TreeBuilder};

/// The children of the root.
type Root = NodeBuilder<ArrayNodeDefinition<TreeBuilder>>;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_api")?;
    let root = tree.get_root_node().children();
    root.boolean_node("enabled")?.default_false()?;
    for name in ["order_states_to_filter_out", "operations_to_remove"] {
        root.array_node(name, None)?.scalar_prototype()?;
    }
    root.variable_node("default_image_filter")?
        .default_value("sylius_original")?;
    add_payment_request(&root)?;
    root.array_node("eager_loading", None)?
        .add_defaults_if_not_set()
        .children()
        .boolean_node("force_eager")?
        .info("Value of the \"forceEager\" option applied to Sylius API read operations that do not define it explicitly. Set it to false to stop fetch-joining every serialized relation on Sylius read operations. Resources not provided by Sylius keep the \"api_platform.eager_loading.force_eager\" setting.")
        .default_true()?;
    root.array_node("filter_eager_loading_extension", None)?
        .add_defaults_if_not_set()
        .children()
        .array_node("restricted_resources", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children()
        .array_node("operations", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .can_be_disabled(None)?
        .children()
        .boolean_node("enabled")?
        .default_true()?;
    add_jwt(&root)?;
    Ok(tree)
}

/// What a customer can do with a payment.
fn add_payment_request(root: &Root) -> Result<(), Error> {
    let actions = root
        .array_node("shop_payment_request", None)?
        .add_defaults_if_not_set()
        .children()
        .array_node("allowed_actions", None)?
        .info("Payment request actions a shop-context caller is allowed to request. Actions such as \"refund\", \"cancel\" or \"payout\" are intentionally excluded.");
    actions.scalar_prototype()?;
    actions.default_value(PhpArray::list(
        ["capture", "authorize", "status", "notify"].map(Value::from),
    ))?;
    Ok(())
}

/// Who a token of each firewall is for.
fn add_jwt(root: &Root) -> Result<(), Error> {
    let expectation = |audience: &str, principal: &str| {
        Value::from(php_array!["audience" => audience, "principal" => principal])
    };
    let firewall = root
        .array_node("jwt", None)?
        .add_defaults_if_not_set()
        .children()
        .array_node("firewall_expectations", None)?
        .info("Maps a firewall name to the JWT \"aud\" claim and the user principal interface expected on that firewall.")
        .use_attribute_as_key("name", true)
        .default_value(php_array![
            "api_admin" => expectation(
                "sylius-api-admin",
                "Sylius\\Component\\Core\\Model\\AdminUserInterface",
            ),
            "api_shop" => expectation(
                "sylius-api-shop",
                "Sylius\\Component\\Core\\Model\\ShopUserInterface",
            ),
        ])?
        .array_prototype()?
        .children();
    for name in ["audience", "principal"] {
        firewall
            .scalar_node(name)?
            .is_required()?
            .cannot_be_empty()?;
    }
    Ok(())
}
