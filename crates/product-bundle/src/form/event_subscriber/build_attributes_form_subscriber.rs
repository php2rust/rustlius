//! `BuildAttributesFormSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/EventSubscriber/BuildAttributesFormSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\BuildAttributesFormSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Sylius\Component\Product\Model\ProductAttributeInterface",
            r"Sylius\Component\Product\Model\ProductAttributeValueInterface",
            r"Sylius\Component\Product\Model\ProductInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
            r"Symfony\Component\Form\FormEvent",
        ])
        .property("private FactoryInterface $attributeValueFactory")
        .property("private TranslationLocaleProviderInterface $localeProvider")
        .method(
            "__construct(\
                 FactoryInterface $attributeValueFactory, TranslationLocaleProviderInterface \
                 $localeProvider)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSetData(FormEvent $event): void", pre_set_data)
        .method("postSubmit(FormEvent $event): void", post_submit)
        .method(
            "private resolveLocalizedAttributes(\
                 ProductInterface $product, ProductAttributeValueInterface \
                 $productAttributeValue): void",
            resolve_localized_attributes,
        )
        .method(
            "private createProductAttributeValue(\
                 ProductAttributeInterface $attribute, string $localeCode): \
                 ProductAttributeValueInterface",
            create_product_attribute_value,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("attributeValueFactory", args[0].clone())?;
    this.set("localeProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["form.pre_set_data" => "preSetData", "form.post_submit" => "postSubmit"],
    ))
}

/// `preSetData()`.
fn pre_set_data(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getData", &[])?;
    assert::is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Product\Model\ProductInterface"),
    ])?;
    let default_locale_code = this
        .get("localeProvider")?
        .call("getDefaultLocaleCode", &[])?;
    let attributes = product.call("getAttributes", &[])?.call(
        "filter",
        &[&{
            let default_locale_code = default_locale_code.clone();
            php::closure(move |args| {
                let attribute = &args[0];
                Ok(Value::from(same(
                    &attribute.call("getLocaleCode", &[])?,
                    &default_locale_code,
                )))
            })
        }],
    )?;
    for (_, attribute) in attributes.pairs()? {
        this.call("resolveLocalizedAttributes", &[&product, &attribute])?;
    }
    Ok(Value::Null)
}

/// `postSubmit()`.
fn post_submit(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getData", &[])?;
    assert::is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Product\Model\ProductInterface"),
    ])?;
    for (_, attribute) in product.call("getAttributes", &[])?.pairs()? {
        if attribute.call("getValue", &[])?.is_null() {
            product.call("removeAttribute", &[&attribute])?;
        }
    }
    Ok(Value::Null)
}

/// `resolveLocalizedAttributes()`.
fn resolve_localized_attributes(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    let product_attribute_value = &args[1];
    let locale_codes = this
        .get("localeProvider")?
        .call("getDefinedLocalesCodes", &[])?;
    for (_, locale_code) in locale_codes.pairs()? {
        if !product
            .call(
                "hasAttributeByCodeAndLocale",
                &[&product_attribute_value.call("getCode", &[])?, &locale_code],
            )?
            .is_truthy()
        {
            let attribute = product_attribute_value.call("getAttribute", &[])?;
            assert::is_instance_of(&[
                &attribute,
                &Value::from(r"Sylius\Component\Product\Model\ProductAttributeInterface"),
            ])?;
            let attribute_value =
                this.call("createProductAttributeValue", &[&attribute, &locale_code])?;
            product.call("addAttribute", &[&attribute_value])?;
        }
    }
    Ok(Value::Null)
}

/// `createProductAttributeValue()`.
fn create_product_attribute_value(this: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
    let locale_code = &args[1];
    let attribute_value = this.get("attributeValueFactory")?.call("createNew", &[])?;
    attribute_value.call("setAttribute", &[attribute])?;
    attribute_value.call("setLocaleCode", &[locale_code])?;
    Ok(attribute_value)
}
