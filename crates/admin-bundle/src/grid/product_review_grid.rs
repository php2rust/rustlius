//! `ProductReviewGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ProductReviewGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ProductReviewGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ProductReviewGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $productClass")
        .method("__construct(string $productClass)", constructor)
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("addOrderBy", &[&Value::from("date"), &Value::from("desc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("rating"), &Value::from("@SyliusAdmin/product_review/grid/field/rating.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.rating")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center", "td_class" => "text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("author"), &Value::from("@SyliusAdmin/shared/grid/field/customer.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.customer")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("title")])?.call("setLabel", &[&Value::from("sylius.ui.title")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("reviewSubject")])?.call("setLabel", &[&Value::from("sylius.ui.product")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("date"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.date")])?.call("setPath", &[&Value::from("createdAt")])?.call("setSortable", &[&Value::from(true), &Value::from("createdAt")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("status"), &Value::from("@SyliusAdmin/product_review/grid/field/status.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.status")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center", "td_class" => "text-center"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("title"), &Value::from("string")])?.call("setLabel", &[&Value::from("sylius.ui.title")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\SelectFilter", "create", &[&Value::from("status"), &Value::from(php_array!["sylius.ui.new" => "new", "sylius.ui.accepted" => "accepted", "sylius.ui.rejected" => "rejected"])])?.call("setLabel", &[&Value::from("sylius.ui.status")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("product"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.product")])?.call("setFormOptions", &[&Value::from(php_array!["multiple" => false, "extra_options" => Value::from(php_array!["class" => this.get("productClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "name"])])])?.call("addOption", &[&Value::from("fields"), &Value::from(php_array!["reviewSubject.id"])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("accept"), &Value::from("apply_transition")])?.call("setLabel", &[&Value::from("sylius.ui.accept")])?.call("setIcon", &[&Value::from("tabler:check")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_product_review_accept", "parameters" => Value::from(php_array!["id" => "resource.id"])]), "class" => "btn-success btn-icon", "show_disabled" => false, "transition" => "accept", "graph" => "sylius_product_review"])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("reject"), &Value::from("apply_transition")])?.call("setLabel", &[&Value::from("sylius.ui.reject")])?.call("setIcon", &[&Value::from("tabler:x")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_product_review_reject", "parameters" => Value::from(php_array!["id" => "resource.id"])]), "class" => "btn-warning btn-icon", "show_disabled" => false, "transition" => "reject", "graph" => "sylius_product_review"])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?.call("withBulkActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[])?])?;
    Ok(Value::Null)
}
