//! `ChannelPricingLogEntryGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ChannelPricingLogEntryGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ChannelPricingLogEntryGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ChannelPricingLogEntryGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setRepositoryMethod", &[&Value::from("createByChannelPricingIdListQueryBuilder"), &Value::from(php_array!["$channelPricingId"])])?.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("price"), &Value::from("@SyliusAdmin/channel_pricing_log_entry/grid/field/price.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.price")])?.call("setPath", &[&Value::from(".")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("originalPrice"), &Value::from("@SyliusAdmin/channel_pricing_log_entry/grid/field/original_price.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.original_price")])?.call("setPath", &[&Value::from(".")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\DateTimeField", "create", &[&Value::from("loggedAt")])?.call("setLabel", &[&Value::from("sylius.ui.logged_at")])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\DateFilter", "create", &[&Value::from("loggedAt")])?.call("setLabel", &[&Value::from("sylius.ui.logged_at")])?])?;
    Ok(Value::Null)
}
