//! `PromotionCouponGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/PromotionCouponGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\PromotionCouponGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\PromotionCouponGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("orderBy", &[&Value::from("used"), &Value::from("desc")])?.call("setRepositoryMethod", &[&Value::from("createQueryBuilderByPromotionId"), &Value::from(php_array!["promotionId" => "$promotionId"])])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("code")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("usageLimit")])?.call("setLabel", &[&Value::from("sylius.ui.usage_limit")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("perCustomerUsageLimit")])?.call("setLabel", &[&Value::from("sylius.ui.per_customer_usage_limit")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("used"), &Value::from("@SyliusAdmin/promotion_coupon/grid/field/used.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.used")])?.call("setSortable", &[&Value::from(true)])?.call("setPath", &[&Value::from(".")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\DateTimeField", "create", &[&Value::from("expiresAt")])?.call("setLabel", &[&Value::from("sylius.ui.expires_at")])?.call("setSortable", &[&Value::from(true)])?.call("setOption", &[&Value::from("format"), &Value::from("d-m-Y")])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("code"), &Value::from("string")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?])?.call("withMainActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("generate"), &Value::from("default")])?.call("setLabel", &[&Value::from("sylius.ui.generate")])?.call("setIcon", &[&Value::from("tabler:arrows-split")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_promotion_coupon_generate", "parameters" => Value::from(php_array!["promotionId" => "$promotionId"])])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\CreateAction", "create", &[])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["parameters" => Value::from(php_array!["promotionId" => "$promotionId"])])])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[&Value::from(php_array!["link" => Value::from(php_array!["parameters" => Value::from(php_array!["id" => "resource.id", "promotionId" => "$promotionId"])])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[&Value::from(php_array!["link" => Value::from(php_array!["parameters" => Value::from(php_array!["id" => "resource.id", "promotionId" => "$promotionId"])])])])?])?.call("withBulkActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction", "create", &[&Value::from(php_array!["link" => Value::from(php_array!["parameters" => Value::from(php_array!["promotionId" => "$promotionId"])])])])?])?;
    Ok(Value::Null)
}
