//! `ProductOptionFieldSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/EventSubscriber/ProductOptionFieldSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\ProductOptionFieldSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Product\Resolver\ProductVariantResolverInterface",
            r"Symfony\Component\Form\FormEvent",
        ])
        .property("private ProductVariantResolverInterface $variantResolver")
        .property("private string $productOptionClass")
        .method(
            "__construct(\
                 ProductVariantResolverInterface $variantResolver, string $productOptionClass)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSetData(FormEvent $event): void", pre_set_data)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("variantResolver", args[0].clone())?;
    this.set("productOptionClass", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["form.pre_set_data" => "preSetData"]))
}

/// `preSetData()`.
fn pre_set_data(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getData", &[])?;
    assert::is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Product\Model\ProductInterface"),
    ])?;
    let form = event.call("getForm", &[])?;
    let disable_options = Value::from(
        !this
            .get("variantResolver")?
            .call("getVariant", &[&product])?
            .is_null(),
    );
    form.call("add", &[&Value::from("options"), &Value::from(r"Symfony\Bridge\Doctrine\Form\Type\EntityType"), &Value::from(php_array!["required" => false, "disabled" => disable_options.clone(), "multiple" => true, "label" => "sylius.form.product.options", "class" => this.get("productOptionClass")?, "choice_name" => "code", "choice_label" => "name", "autocomplete" => true, "attr" => Value::from(php_array!["data-test-product-options-autocomplete" => ""])])])?;
    Ok(Value::Null)
}
