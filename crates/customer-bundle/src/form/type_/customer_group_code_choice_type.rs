//! `CustomerGroupCodeChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CustomerBundle/Form/Type/CustomerGroupCodeChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CustomerBundle\Form\Type\CustomerGroupCodeChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private RepositoryInterface $customerGroupRepository")
        .method(
            "__construct(RepositoryInterface $customerGroupRepository)",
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
    this.set("customerGroupRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addModelTransformer", &[&construct(r"Symfony\Component\Form\ReversedTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\ResourceToIdentifierTransformer", &[&this.get("customerGroupRepository")?, &Value::from("code")])?])?])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CustomerBundle\Form\Type\CustomerGroupChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_customer_group_code_choice".into())
}
