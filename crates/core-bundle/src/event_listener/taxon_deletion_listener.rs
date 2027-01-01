//! `TaxonDeletionListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/TaxonDeletionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\TaxonDeletionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Promotion\Checker\TaxonInPromotionRuleCheckerInterface",
            r"Sylius\Component\Core\Promotion\Updater\Rule\TaxonAwareRuleUpdaterInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private array $ruleUpdaters")
        .property("private RequestStack $requestStack")
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private TaxonInPromotionRuleCheckerInterface $taxonInPromotionRuleChecker")
        .method(
            "__construct(\
                 RequestStack $requestStack, ChannelRepositoryInterface $channelRepository, \
                 TaxonInPromotionRuleCheckerInterface $taxonInPromotionRuleChecker, \
                 TaxonAwareRuleUpdaterInterface ...$ruleUpdaters)",
            constructor,
        )
        .method(
            "protectFromRemovingMenuTaxon(GenericEvent $event): void",
            protect_from_removing_menu_taxon,
        )
        .method(
            "protectFromRemovingTaxonInUseByPromotionRule(\
                 \\Sylius\\Resource\\Symfony\\EventDispatcher\\GenericEvent $event): void",
            protect_from_removing_taxon_in_use_by_promotion_rule,
        )
        .method(
            "removeTaxonFromPromotionRules(GenericEvent $event): void",
            remove_taxon_from_promotion_rules,
        )
        .method(
            "handleRemovingRootTaxonAtPositionZero(GenericEvent $event): void",
            handle_removing_root_taxon_at_position_zero,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("channelRepository", args[1].clone())?;
    this.set("taxonInPromotionRuleChecker", args[2].clone())?;
    let rule_updaters = php::rest(args, 3);
    this.set("ruleUpdaters", rule_updaters.clone())?;
    Ok(Value::Null)
}

/// `protectFromRemovingMenuTaxon()`.
fn protect_from_removing_menu_taxon(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let taxon = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &taxon,
        &Value::from(r"Sylius\Component\Core\Model\TaxonInterface"),
    ])?;
    let channel = this.get("channelRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["menuTaxon" => taxon.clone()])],
    )?;
    if !channel.is_null() {
        let flashes = call_static(
            r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
            "getFlashBag",
            &[&this.get("requestStack")?],
        )?;
        flashes.call(
            "add",
            &[
                &Value::from("error"),
                &Value::from("sylius.taxon.menu_taxon_delete"),
            ],
        )?;
        event.call("stopPropagation", &[])?;
    }
    Ok(Value::Null)
}

/// `protectFromRemovingTaxonInUseByPromotionRule()`.
fn protect_from_removing_taxon_in_use_by_promotion_rule(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let taxon = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &taxon,
        &Value::from(r"Sylius\Component\Core\Model\TaxonInterface"),
    ])?;
    if this
        .get("taxonInPromotionRuleChecker")?
        .call("isInUse", &[&taxon])?
        .is_truthy()
    {
        event.call("setMessageType", &[&Value::from("error")])?;
        event.call(
            "setMessage",
            &[&Value::from("sylius.taxon.in_use_by_promotion_rule")],
        )?;
        event.call("stopPropagation", &[])?;
    }
    Ok(Value::Null)
}

/// `removeTaxonFromPromotionRules()`.
fn remove_taxon_from_promotion_rules(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let taxon = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &taxon,
        &Value::from(r"Sylius\Component\Core\Model\TaxonInterface"),
    ])?;
    let mut updated_promotion_codes = Value::from(PhpArray::new());
    for (_, rule_updater) in this.get("ruleUpdaters")?.pairs()? {
        updated_promotion_codes = php::array_merge(&[
            &updated_promotion_codes,
            &rule_updater.call("updateAfterDeletingTaxon", &[&taxon])?,
        ])?;
    }
    if updated_promotion_codes.is_truthy() {
        let flashes = call_static(
            r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
            "getFlashBag",
            &[&this.get("requestStack")?],
        )?;
        flashes.call("add", &[&Value::from("info"), &Value::from(php_array!["message" => "sylius.promotion.update_rules", "parameters" => Value::from(php_array!["%codes%" => php::implode(&[&Value::from(", "), &php::array_unique(&[&updated_promotion_codes])?])?])])])?;
    }
    Ok(Value::Null)
}

/// `handleRemovingRootTaxonAtPositionZero()`.
fn handle_removing_root_taxon_at_position_zero(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let taxon = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &taxon,
        &Value::from(r"Sylius\Component\Core\Model\TaxonInterface"),
    ])?;
    if same(&taxon.call("getPosition", &[])?, &Value::from(0)) {
        taxon.call("setPosition", &[&Value::from(-1)])?;
    }
    Ok(Value::Null)
}
