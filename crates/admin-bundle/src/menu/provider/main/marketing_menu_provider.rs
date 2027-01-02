//! `MarketingMenuProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Menu/Provider/Main/MarketingMenuProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Menu\Provider\Main\MarketingMenuProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Menu\Provider\MenuProviderInterface"])
        .import(&[r"Knp\Menu\ItemInterface"])
        .method("__invoke(ItemInterface $menu): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let marketing = menu
        .call("addChild", &[&Value::from("marketing")])?
        .call(
            "setLabel",
            &[&Value::from("sylius.menu.admin.main.marketing.header")],
        )?
        .call(
            "setLabelAttribute",
            &[&Value::from("icon"), &Value::from("tabler:percentage")],
        )?;
    marketing.call("addChild", &[&Value::from("promotions"), &Value::from(php_array!["route" => "sylius_admin_promotion_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_promotion_create"]), Value::from(php_array!["route" => "sylius_admin_promotion_update"]), Value::from(php_array!["route" => "sylius_admin_promotion_coupon_index"]), Value::from(php_array!["route" => "sylius_admin_promotion_coupon_create"]), Value::from(php_array!["route" => "sylius_admin_promotion_coupon_update"]), Value::from(php_array!["route" => "sylius_admin_promotion_coupon_generate"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.marketing.cart_promotions")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:shopping-cart-down")])?;
    marketing.call("addChild", &[&Value::from("catalog_promotions"), &Value::from(php_array!["route" => "sylius_admin_catalog_promotion_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_catalog_promotion_create"]), Value::from(php_array!["route" => "sylius_admin_catalog_promotion_update"]), Value::from(php_array!["route" => "sylius_admin_catalog_promotion_show"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.marketing.catalog_promotions")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:bookmark")])?;
    marketing.call("addChild", &[&Value::from("product_reviews"), &Value::from(php_array!["route" => "sylius_admin_product_review_index", "extras" => Value::from(php_array!["routes" => Value::from(php_array![Value::from(php_array!["route" => "sylius_admin_product_review_update"])])])])])?.call("setLabel", &[&Value::from("sylius.menu.admin.main.marketing.product_reviews")])?.call("setLabelAttribute", &[&Value::from("icon"), &Value::from("tabler:news")])?;
    Ok(Value::Null)
}
