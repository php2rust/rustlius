//! `CatalogPromotionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/CatalogPromotionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\CatalogPromotionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .property("private readonly array $scopeTypes")
        .property("private readonly array $actionTypes")
        .method(
            "__construct(array $scopeTypes, array $actionTypes)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("scopeTypes", args[0].clone())?;
    this.set("actionTypes", args[1].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("scopes"), &Value::from(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\AdminBundle\Form\Type\CatalogPromotionScopeType", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "button_add_type" => r"Sylius\Bundle\AdminBundle\Form\Type\AddButtonType", "button_add_options" => Value::from(php_array!["label" => "sylius.ui.add_scope", "types" => this.get("scopeTypes")?]), "button_delete_options" => Value::from(php_array!["label" => false])])])?.call("add", &[&Value::from("actions"), &Value::from(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\AdminBundle\Form\Type\CatalogPromotionActionType", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "button_add_type" => r"Sylius\Bundle\AdminBundle\Form\Type\AddButtonType", "button_add_options" => Value::from(php_array!["label" => "sylius.ui.add_action", "types" => this.get("actionTypes")?]), "button_delete_options" => Value::from(php_array!["label" => false])])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\PromotionBundle\Form\Type\CatalogPromotionType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_catalog_promotion".into())
}
