//! `CartItemTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/CartItemTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Extension\CartItemTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private readonly int $orderItemQuantityModifierLimit")
        .method(
            "__construct(int $orderItemQuantityModifierLimit)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderItemQuantityModifierLimit", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("quantity"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["attr" => Value::from(php_array!["min" => 1]), "label" => "sylius.ui.quantity", "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Range", &[&Value::Null, &Value::from("sylius.cart_item.quantity.not_in_range"), &Value::Null, &Value::Null, &Value::Null, &Value::Null, &Value::from(1), &Value::Null, &this.get("orderItemQuantityModifierLimit")?, &Value::Null, &Value::from(php_array!["sylius"])])?])])])?;
    if options.has_item(&Value::from("product"))?
        && options
            .item(&Value::from("product"))?
            .call("hasVariants", &[])?
            .is_truthy()
        && !options
            .item(&Value::from("product"))?
            .call("isSimple", &[])?
            .is_truthy()
    {
        let type_ = if same(
            &Value::from("choice"),
            &options
                .item(&Value::from("product"))?
                .call("getVariantSelectionMethod", &[])?,
        ) {
            r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantChoiceType".into()
        } else {
            r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantMatchType".into()
        };
        builder.call(
            "add",
            &[
                &Value::from("variant"),
                &type_,
                &Value::from(php_array!["product" => options.item(&Value::from("product"))?]),
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call("setDefined", &[&Value::from(php_array!["product"])])?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("product"),
                &Value::from(r"Sylius\Component\Core\Model\ProductInterface"),
            ],
        )?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\OrderBundle\Form\Type\CartItemType"
    ]))
}
