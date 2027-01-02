//! `ProductImageType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Product/ProductImageType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\Product\ProductImageType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\CoreBundle\Form\Type\ImageType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private string $productVariantClass")
        .method(
            "__construct(\
                 string $dataClass, string $productVariantClass, array $validationGroups = [])",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantClass", args[1].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[2];
    this.call_of(
        r"Sylius\Bundle\CoreBundle\Form\Type\ImageType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Sylius\Bundle\CoreBundle\Form\Type\ImageType",
        "buildForm",
        &[builder, options],
    )?;
    if options.has_item(&Value::from("product"))?
        && options
            .item(&Value::from("product"))?
            .is_a(r"Sylius\Component\Core\Model\ProductInterface")
        && !options
            .item(&Value::from("product"))?
            .call("getId", &[])?
            .is_null()
    {
        builder.call("add", &[&Value::from("productVariants"), &Value::from(r"Symfony\Bridge\Doctrine\Form\Type\EntityType"), &Value::from(php_array!["class" => this.get("productVariantClass")?, "label" => "sylius.ui.product_variants", "multiple" => true, "required" => false, "choice_label" => "descriptor", "choice_value" => "code", "query_builder" => { let options = options.clone(); php::closure(move |args| { let er = &args[0];
er.call("createQueryBuilder", &[&Value::from("o")])?.call("where", &[&Value::from("o.product = :product")])?.call("setParameter", &[&Value::from("product"), &options.item(&Value::from("product"))?])
 }) }])])?.call("add", &[&Value::from("position"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.ui.position", "required" => false, "empty_data" => 0])])?;
    }
    Ok(Value::Null)
}

/// `buildView()`.
fn build_view(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let form = &args[1];
    let options = &args[2];
    this.call_of(
        r"Sylius\Bundle\CoreBundle\Form\Type\ImageType",
        "buildView",
        &[view, form, options],
    )?;
    view.assign_item(
        "vars",
        &[Some("product".into())],
        options.item(&Value::from("product"))?,
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\CoreBundle\Form\Type\ImageType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call("setDefined", &[&Value::from("product")])?;
    resolver.call(
        "setAllowedTypes",
        &[
            &Value::from("product"),
            &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
        ],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_image".into())
}
