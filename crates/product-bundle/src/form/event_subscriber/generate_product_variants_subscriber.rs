//! `GenerateProductVariantsSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/EventSubscriber/GenerateProductVariantsSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\GenerateProductVariantsSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Product\Generator\ProductVariantGeneratorInterface",
            r"Symfony\Component\Form\FormEvent",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpFoundation\Session\Flash\FlashBagInterface",
        ])
        .property("private ProductVariantGeneratorInterface $generator")
        .property("private RequestStack $requestStack")
        .method(
            "__construct(ProductVariantGeneratorInterface $generator, RequestStack $requestStack)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSetData(FormEvent $event): void", pre_set_data)
        .method("private getFlashBag(): FlashBagInterface", get_flash_bag)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("generator", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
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
    match php::attempt(|| {
        this.get("generator")?.call("generate", &[&product])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[
                    r"Sylius\Component\Product\Exception\ProductWithoutOptionsException",
                    r"Sylius\Component\Product\Exception\ProductWithoutOptionsValuesException",
                ],
            ) =>
        {
            let exception = php::caught(thrown);
            this.call("getFlashBag", &[])?.call(
                "add",
                &[&Value::from("error"), &exception.call("getMessage", &[])?],
            )?;
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `getFlashBag()`.
fn get_flash_bag(this: &Value, _: &[Value]) -> Outcome {
    let flash_bag = this
        .get("requestStack")?
        .call("getSession", &[])?
        .call("getBag", &[&Value::from("flashes")])?;
    assert::is_instance_of(&[
        &flash_bag,
        &Value::from(r"Symfony\Component\HttpFoundation\Session\Flash\FlashBagInterface"),
    ])?;
    Ok(flash_bag)
}
