//! `DeliveryTimeComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Common/DeliveryTimeComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Common\DeliveryTimeComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Provider\DeliveryTimeProviderInterface",
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Symfony\Contracts\Translation\TranslatorInterface",
        ])
        .property("private readonly DeliveryTimeProviderInterface $deliveryTimeProvider")
        .property("private readonly ChannelContextInterface $channelContext")
        .property("private readonly TranslatorInterface $translator")
        .method(
            "__construct(\
                 DeliveryTimeProviderInterface $deliveryTimeProvider, ChannelContextInterface \
                 $channelContext, TranslatorInterface $translator)",
            constructor,
        )
        .method("deliveryTime(): ?string", delivery_time)
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "deliveryTime",
            "ExposeInTemplate",
            &[("0", "delivery_time".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("deliveryTimeProvider", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("translator", args[2].clone())?;
    Ok(Value::Null)
}

/// `deliveryTime()`.
fn delivery_time(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    if !channel.is_a(r"Sylius\Component\Core\Model\ChannelInterface") {
        return Ok(Value::Null);
    }
    let delivery_time = this
        .get("deliveryTimeProvider")?
        .call("provide", &[&channel])?;
    if delivery_time.is_null() {
        return Ok(Value::Null);
    }
    if same(
        &delivery_time.item(&Value::from("minimumDays"))?,
        &delivery_time.item(&Value::from("maximumDays"))?,
    ) {
        return this.get("translator")?.call(
            "trans",
            &[
                &Value::from("sylius.ui.delivery_time.exact"),
                &Value::from(
                    php_array!["%count%" => delivery_time.item(&Value::from("minimumDays"))?],
                ),
            ],
        );
    }
    this.get("translator")?.call("trans", &[&Value::from("sylius.ui.delivery_time.range"), &Value::from(php_array!["%min%" => delivery_time.item(&Value::from("minimumDays"))?, "%max%" => delivery_time.item(&Value::from("maximumDays"))?])])
}
