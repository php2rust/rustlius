//! The configuration `sylius_shop`.
//!
//! Upstream: sylius/shop-bundle DependencyInjection/Configuration.php

use package_bundle::validation::is_no_string;
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::Error;
use symfony_config::definition::builder::{ArrayNodeDefinition, NodeBuilder, TreeBuilder};

/// The children of the root.
type Root = NodeBuilder<ArrayNodeDefinition<TreeBuilder>>;

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("sylius_shop")?;
    let root = tree.get_root_node().children();
    root.enum_node("locale_switcher")?
        .values(vec![Value::from("storage"), Value::from("url")])?
        .default_value("url")?;
    root.scalar_node("firewall_context_name")?
        .default_value("shop")?;
    add_checkout_resolver(&root)?;
    root.array_node("product_grid", None)?
        .add_defaults_if_not_set()
        .children()
        .boolean_node("include_all_descendants")?
        .default_false()?;
    add_order_pay(&root)?;
    Ok(tree)
}

/// The pages of the checkout.
fn add_checkout_resolver(root: &Root) -> Result<(), Error> {
    let resolver = root
        .array_node("checkout_resolver", None)?
        .add_defaults_if_not_set()
        .children();
    resolver.boolean_node("enabled")?.default_true()?;
    resolver
        .scalar_node("pattern")?
        .default_value("/checkout/.+")?
        .validate()
        .if_true_with(is_no_string)
        .then_invalid("Invalid pattern \"%s\"")
        .end()?;
    resolver
        .array_node("route_map", None)?
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children()
        .scalar_node("route")?
        .cannot_be_empty()?
        .is_required()?;
    Ok(())
}

/// The pages before and after a payment.
fn add_order_pay(root: &Root) -> Result<(), Error> {
    let pay = root
        .array_node("order_pay", None)?
        .add_defaults_if_not_set()
        .children();
    for (name, route, parameter) in [
        (
            "payment_request_pay_route",
            "sylius_shop_payment_request_pay",
            Some(("hash", "paymentRequest.getHash()")),
        ),
        (
            "after_pay_route",
            "sylius_shop_order_after_pay",
            Some(("hash", "paymentRequest.getHash()")),
        ),
        ("payum_after_pay_route", "sylius_shop_order_after_pay", None),
        ("final_route", "sylius_shop_order_thank_you", None),
        (
            "retry_route",
            "sylius_shop_order_show",
            Some(("tokenValue", "order.getTokenValue()")),
        ),
    ] {
        pay.scalar_node(name)?.default_value(route)?;
        let parameters = pay.array_node(&format!("{name}_parameters"), None)?;
        if name == "payum_after_pay_route" {
            parameters
                .default_value(PhpArray::new())?
                .use_attribute_as_key("name", true)
                .scalar_prototype()?;
            continue;
        }
        let parameters = parameters.add_defaults_if_not_set();
        if let Some((key, expression)) = parameter {
            parameters
                .children()
                .scalar_node(key)?
                .default_value(expression)?;
        }
    }
    Ok(())
}
