//! `CatalogPromotionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/CatalogPromotionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\CatalogPromotionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .property("private string $catalogPromotionTranslationType")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, string \
                 $catalogPromotionTranslationType)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionTranslationType", args[2].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[1];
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
    builder.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[])?])?.call("add", &[&Value::from("name"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.catalog_promotion.name"])])?.call("add", &[&Value::from("translations"), &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceTranslationsType"), &Value::from(php_array!["entry_type" => this.get("catalogPromotionTranslationType")?, "label" => "sylius.form.catalog_promotion.translations"])])?.call("add", &[&Value::from("enabled"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.catalog_promotion.enabled", "required" => false])])?.call("add", &[&Value::from("priority"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\NumberType"), &Value::from(php_array!["label" => "sylius.form.catalog_promotion.priority", "required" => false])])?.call("add", &[&Value::from("startDate"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"), &Value::from(php_array!["label" => "sylius.form.catalog_promotion.start_date", "date_widget" => "single_text", "time_widget" => "single_text", "with_seconds" => true, "required" => false])])?.call("add", &[&Value::from("endDate"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"), &Value::from(php_array!["label" => "sylius.form.catalog_promotion.end_date", "date_widget" => "single_text", "time_widget" => "single_text", "with_seconds" => true, "required" => false])])?.call("add", &[&Value::from("exclusive"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.promotion.exclusive", "required" => false])])?.call("add", &[&Value::from("scopes"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CollectionType"), &Value::from(php_array!["label" => "sylius.ui.scopes", "entry_type" => r"Sylius\Bundle\PromotionBundle\Form\Type\CatalogPromotionScopeType", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "required" => false])])?.call("add", &[&Value::from("actions"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CollectionType"), &Value::from(php_array!["label" => "sylius.ui.actions", "entry_type" => r"Sylius\Bundle\PromotionBundle\Form\Type\CatalogPromotionActionType", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "required" => false])])?;
    builder.call(
        "addEventListener",
        &[
            &Value::from("form.pre_submit"),
            &php::closure(move |args| {
                let event = &args[0];
                let mut data = event.call("getData", &[])?;
                if data.has_item(&Value::from("startDate"))?
                    && !same(
                        &data
                            .item(&Value::from("startDate"))?
                            .item(&Value::from("date"))?,
                        &Value::from(""),
                    )
                    && same(
                        &data
                            .item(&Value::from("startDate"))?
                            .item(&Value::from("time"))?,
                        &Value::from(""),
                    )
                {
                    php::assign(
                        &mut data,
                        &[Some("startDate".into()), Some("time".into())],
                        "00:00:00".into(),
                    )?;
                }
                if data.has_item(&Value::from("endDate"))?
                    && !same(
                        &data
                            .item(&Value::from("endDate"))?
                            .item(&Value::from("date"))?,
                        &Value::from(""),
                    )
                    && same(
                        &data
                            .item(&Value::from("endDate"))?
                            .item(&Value::from("time"))?,
                        &Value::from(""),
                    )
                {
                    php::assign(
                        &mut data,
                        &[Some("endDate".into()), Some("time".into())],
                        "23:59:59".into(),
                    )?;
                }
                event.call("setData", &[&data])?;
                Ok(Value::Null)
            }),
        ],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_catalog_promotion".into())
}
