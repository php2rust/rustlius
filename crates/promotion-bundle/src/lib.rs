//! Port of sylius/promotion-bundle: promotions, coupons and catalog promotions.
//!
//! Upstream: sylius/promotion-bundle

mod configuration;
mod constants;
pub mod controller;
pub mod criteria;
pub mod doctrine;
pub mod form;
pub mod provider;
mod resources;
pub mod validator;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::registry::{TypeRegistry, require, tagged, tagged_references};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

const ALIAS: &str = "sylius_promotion";

/// The bundle of sylius/promotion-bundle.
#[derive(Debug)]
pub struct SyliusPromotionBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusPromotionBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\PromotionBundle\\SyliusPromotionBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\PromotionBundle\\DependencyInjection\\SyliusPromotionExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/PromotionBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        controller::declare();
        form::declare();
        validator::declare();
        provider::declare();
        criteria::declare();
        doctrine::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Promotion\\Model")?;
        add_passes(
            container,
            &[
                (
                    "Sylius\\Bundle\\PromotionBundle\\DependencyInjection\\Compiler\\CompositePromotionEligibilityCheckerPass",
                    set_eligibility_checkers,
                ),
                (
                    "Sylius\\Bundle\\PromotionBundle\\DependencyInjection\\Compiler\\CompositePromotionCouponEligibilityCheckerPass",
                    set_coupon_eligibility_checkers,
                ),
                (
                    "Sylius\\Bundle\\PromotionBundle\\DependencyInjection\\Compiler\\RegisterRuleCheckersPass",
                    register_rule_checkers,
                ),
                (
                    "Sylius\\Bundle\\PromotionBundle\\DependencyInjection\\Compiler\\RegisterPromotionActionsPass",
                    register_actions,
                ),
                (
                    "Sylius\\Bundle\\PromotionBundle\\DependencyInjection\\Compiler\\SetCatalogPromotionActionTypesPass",
                    set_catalog_action_types,
                ),
                (
                    "Sylius\\Bundle\\PromotionBundle\\DependencyInjection\\Compiler\\SetCatalogPromotionScopeTypesPass",
                    set_catalog_scope_types,
                ),
            ],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        services.load("services/integrations/doctrine/orm")?;
        register_resources(
            ALIAS,
            "sylius",
            config,
            &config::array(config, "resources"),
            &mut services.container(),
        )?;
        services.container().set_parameter(
            "sylius.promotion.promotion_action.validation_groups",
            config::at(config::get(config, "promotion_action"), "validation_groups").clone(),
        )?;
        services.container().set_parameter(
            "sylius.promotion.promotion_rule.validation_groups",
            config::at(config::get(config, "promotion_rule"), "validation_groups").clone(),
        )?;
        services.container().set_parameter(
            "sylius.promotion.catalog_promotion_action.validation_groups",
            config::at(
                config::get(config, "catalog_promotion_action"),
                "validation_groups",
            )
            .clone(),
        )?;
        services.container().set_parameter(
            "sylius.promotion.catalog_promotion_scope.validation_groups",
            config::at(
                config::get(config, "catalog_promotion_scope"),
                "validation_groups",
            )
            .clone(),
        )?;
        autoconfigure(&mut services.container());
        Ok(())
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\PromotionBundle\\Attribute\\AsCatalogPromotionVariantChecker",
        "sylius.catalog_promotion.variant_checker",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("priority", 1, 0),
        ],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\PromotionBundle\\Attribute\\AsPromotionAction",
        "sylius.promotion_action",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("form_type", 2, Value::Null).of("formType"),
            TagValue::new("priority", 3, 0),
        ],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\PromotionBundle\\Attribute\\AsPromotionCouponEligibilityChecker",
        "sylius.promotion_coupon_eligibility_checker",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\PromotionBundle\\Attribute\\AsPromotionEligibilityChecker",
        "sylius.promotion_eligibility_checker",
        vec![TagValue::new("priority", 0, 0)],
    );
    tag_attribute(
        container,
        "Sylius\\Bundle\\PromotionBundle\\Attribute\\AsPromotionRuleChecker",
        "sylius.promotion_rule_checker",
        vec![
            TagValue::new("type", 0, Value::Null),
            TagValue::new("label", 1, Value::Null),
            TagValue::new("form_type", 2, Value::Null).of("formType"),
            TagValue::new("priority", 3, 0),
        ],
    );
}

/// The checkers that decide if a promotion applies.
fn set_eligibility_checkers(container: &mut ContainerBuilder) -> Result<()> {
    if container.has("sylius.checker.promotion_eligibility") {
        let checkers = tagged_references(container, "sylius.promotion_eligibility_checker")?;
        container
            .get_definition("sylius.checker.promotion_eligibility")?
            .set_arguments(php_array![checkers]);
    }
    Ok(())
}

/// The checkers that decide if a coupon applies.
fn set_coupon_eligibility_checkers(container: &mut ContainerBuilder) -> Result<()> {
    if container.has("sylius.checker.promotion_coupon_eligibility") {
        let checkers = tagged_references(container, "sylius.promotion_coupon_eligibility_checker")?;
        container
            .get_definition("sylius.checker.promotion_coupon_eligibility")?
            .set_arguments(php_array![checkers]);
    }
    Ok(())
}

/// The rules of a promotion.
fn register_rule_checkers(container: &mut ContainerBuilder) -> Result<()> {
    TypeRegistry { registry: "sylius.registry.promotion.rule_checker", forms: "sylius.form_registry.promotion_rule_checker", tag: "sylius.promotion_rule_checker", key: "type", required: &["type", "label", "form_type"], message: "Tagged rule checker `{id}` needs to have `type`, `form_type` and `label` attributes.", parameter: "sylius.promotion_rules" }.fill(container)
}

/// The actions of a promotion.
fn register_actions(container: &mut ContainerBuilder) -> Result<()> {
    TypeRegistry { registry: "sylius.registry.promotion_action", forms: "sylius.form_registry.promotion_action", tag: "sylius.promotion_action", key: "type", required: &["type", "label", "form_type"], message: "Tagged promotion action `{id}` needs to have `type`, `form_type` and `label` attributes.", parameter: "sylius.promotion_actions" }.fill(container)
}

/// The parameter `parameter` with the type of each service with `tag`.
fn set_types(
    container: &mut ContainerBuilder,
    tag: &str,
    what: &str,
    parameter: &str,
) -> Result<()> {
    let mut types = Vec::new();
    for (id, attributes) in tagged(container, tag)? {
        require(
            &attributes,
            &["type"],
            format!("Tagged catalog promotion {what} `{id}` needs to have `type` attribute."),
        )?;
        types.push(config::get(&attributes, "type").clone());
    }
    container.set_parameter(parameter, PhpArray::list(types))
}

/// The types of the actions of a catalog promotion.
fn set_catalog_action_types(container: &mut ContainerBuilder) -> Result<()> {
    set_types(
        container,
        "sylius.catalog_promotion.price_calculator",
        "price calculator",
        "sylius.catalog_promotion.actions_types",
    )
}

/// The types of the scopes of a catalog promotion.
fn set_catalog_scope_types(container: &mut ContainerBuilder) -> Result<()> {
    set_types(
        container,
        "sylius.catalog_promotion.variant_checker",
        "variant checker",
        "sylius.catalog_promotion.scopes_types",
    )
}
