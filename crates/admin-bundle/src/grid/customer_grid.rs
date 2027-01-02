//! `CustomerGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/CustomerGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\CustomerGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\CustomerGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $customerGroupClass")
        .method("__construct(string $customerGroupClass)", constructor)
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerGroupClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("addOrderBy", &[&Value::from("createdAt"), &Value::from("desc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("email"), &Value::from("@SyliusAdmin/shared/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.email")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("lastName")])?.call("setLabel", &[&Value::from("sylius.ui.last_name")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("firstName")])?.call("setLabel", &[&Value::from("sylius.ui.first_name")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("createdAt"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.registration_date")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("enabled"), &Value::from("@SyliusAdmin/customer/grid/field/enabled.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.enabled")])?.call("setPath", &[&Value::from(".")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("verified"), &Value::from("@SyliusAdmin/shared/grid/field/boolean.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.verified")])?.call("setPath", &[&Value::from("user?.verified")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter", "create", &[&Value::from("search"), &Value::from(php_array!["email", "firstName", "lastName"])])?.call("setLabel", &[&Value::from("sylius.ui.search")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("group"), &Value::from("ux_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.customer_groups")])?.call("setFormOptions", &[&Value::from(php_array!["multiple" => true, "extra_options" => Value::from(php_array!["class" => this.get("customerGroupClass")?, "choice_label" => "name"])])])?.call("setOptions", &[&Value::from(php_array!["fields" => Value::from(php_array!["group.id"])])])?])?.call("withMainActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\CreateAction", "create", &[])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("show_orders"), &Value::from("show")])?.call("setLabel", &[&Value::from("sylius.ui.show_orders")])?.call("setIcon", &[&Value::from("tabler:shopping-bag")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_customer_order_index", "parameters" => Value::from(php_array!["id" => "resource.id"])])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\ShowAction", "create", &[])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[])?])?;
    Ok(Value::Null)
}
