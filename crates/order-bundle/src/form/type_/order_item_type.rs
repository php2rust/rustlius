//! `OrderItemType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Form/Type/OrderItemType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Form\Type\OrderItemType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\Form\DataMapperInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private DataMapperInterface $dataMapper")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, DataMapperInterface $dataMapper)",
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
    this.set("dataMapper", args[2].clone())?;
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
    builder.call("add", &[&Value::from("quantity"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["attr" => Value::from(php_array!["min" => 1]), "label" => "sylius.ui.quantity"])])?.call("setDataMapper", &[&this.get("dataMapper")?])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_order_item".into())
}
