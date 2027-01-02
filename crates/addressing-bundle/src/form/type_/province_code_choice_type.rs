//! `ProvinceCodeChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/Type/ProvinceCodeChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Form\Type\ProvinceCodeChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private RepositoryInterface $provinceRepository")
        .method(
            "__construct(RepositoryInterface $provinceRepository)",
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
    this.set("provinceRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addModelTransformer", &[&construct(r"Symfony\Component\Form\ReversedTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\ResourceToIdentifierTransformer", &[&this.get("provinceRepository")?, &Value::from("code")])?])?])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\AddressingBundle\Form\Type\ProvinceChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_province_code_choice".into())
}
