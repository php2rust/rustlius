//! `CartType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/CartType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Form\Type\CartType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("items"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\ShopBundle\Form\Type\CartItemType", "allow_add" => false, "allow_delete" => true, "by_reference" => false, "label" => "sylius.form.cart.items"])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shop_cart".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\OrderBundle\Form\Type\CartType".into())
}
