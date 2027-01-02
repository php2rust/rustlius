//! `ProductVariantWithCatalogPromotionGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ProductVariantWithCatalogPromotionGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ProductVariantWithCatalogPromotionGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\AdminBundle\Grid\ProductVariantWithCatalogPromotionGridInterface",
        ])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $locale")
        .method("__construct(string $locale)", constructor)
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("locale", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("setRepositoryMethod", &[&Value::from("createCatalogPromotionListQueryBuilder"), &Value::from(php_array![this.get("locale")?, "expr:notFoundOnNull(service(\"sylius.repository.catalog_promotion\").find($id))"])])?.call("addOrderBy", &[&Value::from("code"), &Value::from("asc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("name"), &Value::from("@SyliusAdmin/product_variant/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?.call("setPath", &[&Value::from(".")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("code")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("enabled"), &Value::from("@SyliusAdmin/shared/grid/field/boolean.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.enabled")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("inventory"), &Value::from("@SyliusAdmin/product_variant/grid/field/inventory.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.inventory")])?.call("setPath", &[&Value::from(".")])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("code"), &Value::from("string")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter", "create", &[&Value::from("name"), &Value::from(php_array!["translation.name"])])?.call("setLabel", &[&Value::from("sylius.ui.name")])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("show_product"), &Value::from("show")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_product_show", "parameters" => Value::from(php_array!["id" => "resource.product.id"])])])])?.call("setLabel", &[&Value::from("sylius.ui.show_product")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[&Value::from(php_array!["link" => Value::from(php_array!["parameters" => Value::from(php_array!["id" => "resource.id", "productId" => "resource.product.id"])])])])?])?;
    Ok(Value::Null)
}
