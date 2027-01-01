//! `TaxonDeletionEventSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventSubscriber/TaxonDeletionEventSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventSubscriber\TaxonDeletionEventSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Promotion\Checker\TaxonInPromotionRuleCheckerInterface",
            r"Symfony\Component\HttpKernel\Event\ViewEvent",
        ])
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private TaxonInPromotionRuleCheckerInterface $taxonInPromotionRuleChecker")
        .method(
            "__construct(\
                 ChannelRepositoryInterface $channelRepository, \
                 TaxonInPromotionRuleCheckerInterface $taxonInPromotionRuleChecker)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "protectFromRemovingMenuTaxon(ViewEvent $event): void",
            protect_from_removing_menu_taxon,
        )
        .method(
            "protectFromRemovingTaxonInUseByPromotionRule(ViewEvent $event): void",
            protect_from_removing_taxon_in_use_by_promotion_rule,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("taxonInPromotionRuleChecker", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.view" => Value::from(php_array![Value::from(php_array!["protectFromRemovingMenuTaxon", 33]), Value::from(php_array!["protectFromRemovingTaxonInUseByPromotionRule", 33])])],
    ))
}

/// `protectFromRemovingMenuTaxon()`.
fn protect_from_removing_menu_taxon(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let taxon = event.call("getControllerResult", &[])?;
    let method = event.call("getRequest", &[])?.call("getMethod", &[])?;
    if !taxon.is_a(r"Sylius\Component\Core\Model\TaxonInterface")
        || !same(&method, &Value::from("DELETE"))
    {
        return Ok(Value::Null);
    }
    let channel = this.get("channelRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["menuTaxon" => taxon.clone()])],
    )?;
    if !channel.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\CannotRemoveMenuTaxonException",
            &[&taxon.call("getCode", &[])?],
        )?);
    }
    Ok(Value::Null)
}

/// `protectFromRemovingTaxonInUseByPromotionRule()`.
fn protect_from_removing_taxon_in_use_by_promotion_rule(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let taxon = event.call("getControllerResult", &[])?;
    let method = event.call("getRequest", &[])?.call("getMethod", &[])?;
    if !taxon.is_a(r"Sylius\Component\Core\Model\TaxonInterface")
        || !same(&method, &Value::from("DELETE"))
    {
        return Ok(Value::Null);
    }
    if this
        .get("taxonInPromotionRuleChecker")?
        .call("isInUse", &[&taxon])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Component\Core\Exception\ResourceDeleteException",
            &[
                &Value::Null,
                &Value::from("Cannot delete a taxon that is in use by a promotion rule."),
            ],
        )?);
    }
    Ok(Value::Null)
}
