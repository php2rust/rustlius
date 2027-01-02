//! `ProductGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ProductGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ProductGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ProductGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $productClass")
        .property("private readonly string $channelClass")
        .property("private readonly string $taxonClass")
        .method(
            "__construct(string $productClass, string $channelClass, string $taxonClass)",
            constructor,
        )
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .getter("getResourceClass(): string", "productClass")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productClass", args[0].clone())?;
    this.set("channelClass", args[1].clone())?;
    this.set("taxonClass", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setRepositoryMethod", &[&Value::from("createListQueryBuilder"), &Value::from(php_array!["expr:service('sylius.context.locale').getLocaleCode()"])])?.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("addOrderBy", &[&Value::from("code"), &Value::from("asc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("image"), &Value::from("@SyliusAdmin/product/grid/field/product_image.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.image")])?.call("setPath", &[&Value::from(".")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("name"), &Value::from("@SyliusAdmin/product/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?.call("setSortable", &[&Value::from(true), &Value::from("translation.name")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-33"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("code"), &Value::from("@SyliusAdmin/shared/grid/field/code.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("mainTaxon"), &Value::from("@SyliusAdmin/product/grid/field/main_taxon.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.main_taxon")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("enabled"), &Value::from("@SyliusAdmin/shared/grid/field/boolean.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.enabled")])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter", "create", &[&Value::from("search"), &Value::from(php_array!["code", "translation.name"])])?.call("setLabel", &[&Value::from("sylius.ui.search")])?.call("addFormOption", &[&Value::from("type"), &Value::from("contains")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\BooleanFilter", "create", &[&Value::from("enabled")])?.call("setLabel", &[&Value::from("sylius.ui.enabled")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\EntityFilter", "create", &[&Value::from("channel"), &this.get("channelClass")?, &Value::Null, &Value::from(php_array!["channels.id"])])?.call("setLabel", &[&Value::from("sylius.ui.channel")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("taxon"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.taxon")])?.call("setFormOptions", &[&Value::from(php_array!["multiple" => false, "extra_options" => Value::from(php_array!["class" => this.get("taxonClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "fullname"])])])?.call("addOption", &[&Value::from("fields"), &Value::from(php_array!["productTaxons.taxon.id"])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("main_taxon"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.main_taxon")])?.call("setFormOptions", &[&Value::from(php_array!["multiple" => false, "extra_options" => Value::from(php_array!["class" => this.get("taxonClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "fullname"])])])?.call("addOption", &[&Value::from("fields"), &Value::from(php_array!["mainTaxon.id"])])?])?.call("withMainActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("create"), &Value::from("links")])?.call("setLabel", &[&Value::from("sylius.ui.create")])?.call("setOptions", &[&Value::from(php_array!["class" => "primary", "icon" => "tabler:plus", "header" => Value::from(php_array!["icon" => "tabler:cube", "label" => "sylius.ui.type"]), "links" => Value::from(php_array!["simple" => Value::from(php_array!["label" => "sylius.ui.simple_product", "route" => "sylius_admin_product_create_simple"]), "configurable" => Value::from(php_array!["label" => "sylius.ui.configurable_product", "route" => "sylius_admin_product_create"])])])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("details"), &Value::from("show")])?.call("setLabel", &[&Value::from("sylius.ui.details")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?.call("withSubItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("variants"), &Value::from("list")])?.call("setLabel", &[&Value::from("sylius.ui.variants")])?.call("setOptions", &[&Value::from(php_array!["links" => Value::from(php_array!["index" => Value::from(php_array!["label" => "sylius.ui.list_variants", "route" => "sylius_admin_product_variant_index", "parameters" => Value::from(php_array!["productId" => "resource.id"])]), "create" => Value::from(php_array!["label" => "sylius.ui.create", "route" => "sylius_admin_product_variant_create", "parameters" => Value::from(php_array!["productId" => "resource.id"])]), "generate" => Value::from(php_array!["label" => "sylius.ui.generate", "route" => "sylius_admin_product_variant_generate", "visible" => "resource.hasOptions", "parameters" => Value::from(php_array!["productId" => "resource.id"])])])])])?])?.call("withBulkActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?;
    Ok(Value::Null)
}
