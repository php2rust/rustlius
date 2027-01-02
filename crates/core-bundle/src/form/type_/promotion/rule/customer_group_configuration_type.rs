//! `CustomerGroupConfigurationType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Promotion/Rule/CustomerGroupConfigurationType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Form\Type\Promotion\Rule\CustomerGroupConfigurationType";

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
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("group_code"), &Value::from(r"Sylius\Bundle\CustomerBundle\Form\Type\CustomerGroupCodeChoiceType"), &Value::from(php_array!["label" => "sylius.form.promotion_rule.customer_group.group", "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\NotBlank", &[&Value::Null, &Value::Null, &Value::Null, &Value::Null, &Value::from(php_array!["sylius"])])?, construct(r"Symfony\Component\Validator\Constraints\Type", &[&Value::from("string"), &Value::Null, &Value::from(php_array!["sylius"])])?])])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_rule_customer_group_configuration".into())
}
