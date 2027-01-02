//! `ProductGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Grid/ProductGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Grid\ProductGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ShopBundle\Grid\ProductGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setRepositoryMethod", &[&Value::from("createShopListQueryBuilder"), &Value::from(php_array!["channel" => "expr:service('sylius.context.channel').getChannel()", "taxon" => "expr:notFoundOnNull(service('sylius.repository.taxon').findOneBySlug($slug, \
                 service('sylius.context.locale').getLocaleCode()))", "locale" => "expr:service('sylius.context.locale').getLocaleCode()", "sorting" => "expr:service('request_stack').getCurrentRequest().query.all('sorting')", "includeAllDescendants" => "expr:parameter('sylius_shop.product_grid.include_all_descendants')"])])?.call("orderBy", &[&Value::from("position"), &Value::from("asc")])?.call("setLimits", &[&Value::from(php_array![9, 18, 27])])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\DateTimeField", "create", &[&Value::from("createdAt")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("position")])?.call("setSortable", &[&Value::from(true), &Value::from("productTaxon.position")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("name")])?.call("setSortable", &[&Value::from(true), &Value::from("translation.name")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\Field", "create", &[&Value::from("price"), &Value::from("int")])?.call("setSortable", &[&Value::from(true), &Value::from("channelPricing.price")])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("search"), &Value::from("shop_string")])?.call("setLabel", &[&Value::from(false)])?.call("addOption", &[&Value::from("fields"), &Value::from(php_array!["translation.name"])])?.call("addFormOption", &[&Value::from("type"), &Value::from("contains")])?])?;
    Ok(Value::Null)
}
