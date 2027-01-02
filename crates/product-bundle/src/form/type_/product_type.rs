//! `ProductType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Component\Product\Resolver\ProductVariantResolverInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormEvent",
        ])
        .property("private string $productOptionClass")
        .property("private ProductVariantResolverInterface $variantResolver")
        .property("private FactoryInterface $attributeValueFactory")
        .property("private TranslationLocaleProviderInterface $localeProvider")
        .method(
            "__construct(\
                 string $dataClass, string $productOptionClass, array $validationGroups, \
                 ProductVariantResolverInterface $variantResolver, FactoryInterface \
                 $attributeValueFactory, TranslationLocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "private addCodeField(FormEvent $event): void",
            add_code_field,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productOptionClass", args[1].clone())?;
    this.set("variantResolver", args[3].clone())?;
    this.set("attributeValueFactory", args[4].clone())?;
    this.set("localeProvider", args[5].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[2];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\ProductOptionFieldSubscriber", &[&this.get("variantResolver")?, &this.get("productOptionClass")?])?])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\SimpleProductSubscriber", &[])?])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\BuildAttributesFormSubscriber", &[&this.get("attributeValueFactory")?, &this.get("localeProvider")?])?])?.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::bound(this, "addCodeField")])?.call("add", &[&Value::from("enabled"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.product.enabled"])])?.call("add", &[&Value::from("translations"), &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceTranslationsType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\ProductBundle\Form\Type\ProductTranslationType", "label" => "sylius.form.product.translations"])])?.call("add", &[&Value::from("attributes"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\ProductBundle\Form\Type\ProductAttributeValueType", "required" => false, "prototype" => true, "allow_add" => true, "allow_delete" => true, "by_reference" => false, "label" => false])])?.call("add", &[&Value::from("associations"), &Value::from(r"Sylius\Bundle\ProductBundle\Form\Type\ProductAssociationsType"), &Value::from(php_array!["label" => false])])?;
    Ok(Value::Null)
}

/// `addCodeField()`.
fn add_code_field(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getData", &[])?;
    if product.is_null() {
        return Ok(Value::Null);
    }
    event.call("getForm", &[])?.call("add", &[&Value::from("code"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.ui.code", "disabled" => !product.call("getId", &[])?.is_null()])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product".into())
}
