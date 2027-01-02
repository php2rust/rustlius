//! `PromotionCouponToCodeType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/PromotionCouponToCodeType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionCouponToCodeType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Sylius\Component\Promotion\Model\PromotionCouponInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private RepositoryInterface $promotionCouponRepository")
        .method(
            "__construct(RepositoryInterface $promotionCouponRepository)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("transform($value): string", transform)
        .method(
            "reverseTransform($value): ?PromotionCouponInterface",
            reverse_transform,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("promotionCouponRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addModelTransformer", &[this])?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() {
        return Ok("".into());
    }
    if !value.is_a(r"Sylius\Component\Promotion\Model\PromotionCouponInterface") {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\UnexpectedTypeException",
            &[
                value,
                &Value::from(r"Sylius\Component\Promotion\Model\PromotionCouponInterface"),
            ],
        )?);
    }
    value.call("getCode", &[])
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() || same(&Value::from(""), value) {
        return Ok(Value::Null);
    }
    this.get("promotionCouponRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => value.clone()])],
    )
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(
            php_array!["data_class" => Value::Null, "label" => "sylius.ui.code"],
        )],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\TextType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_coupon_to_code".into())
}
