//! `CartTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/CartTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Extension\CartTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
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

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("promotionCoupon"), &Value::from(r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionCouponToCodeType"), &Value::from(php_array!["by_reference" => false, "label" => "sylius.form.cart.coupon", "required" => false])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setNormalizer",
        &[
            &Value::from("validation_groups"),
            &php::closure(move |args| {
                let validation_groups = &args[1];
                Ok({
                    let validation_groups = validation_groups.clone();
                    php::closure(move |args| {
                        let form = &args[0];
                        let mut validation_groups = validation_groups.clone();
                        if form
                            .call("get", &[&Value::from("promotionCoupon")])?
                            .call("getNormData", &[])?
                            .is_truthy()
                        {
                            php::assign(
                                &mut validation_groups,
                                &[None],
                                "sylius_promotion_coupon".into(),
                            )?;
                        }
                        Ok(validation_groups)
                    })
                })
            }),
        ],
    )?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\OrderBundle\Form\Type\CartType"
    ]))
}
