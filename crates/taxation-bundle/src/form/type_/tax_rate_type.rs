//! `TaxRateType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxationBundle/Form/Type/TaxRateType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\TaxationBundle\Form\Type\TaxRateType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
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
    builder.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[])?])?.call("add", &[&Value::from("name"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.tax_rate.name"])])?.call("add", &[&Value::from("category"), &Value::from(r"Sylius\Bundle\TaxationBundle\Form\Type\TaxCategoryChoiceType"), &Value::from(php_array!["label" => "sylius.form.tax_rate.category"])])?.call("add", &[&Value::from("calculator"), &Value::from(r"Sylius\Bundle\TaxationBundle\Form\Type\TaxCalculatorChoiceType"), &Value::from(php_array!["label" => "sylius.form.tax_rate.calculator"])])?.call("add", &[&Value::from("amount"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\PercentType"), &Value::from(php_array!["label" => "sylius.form.tax_rate.amount", "scale" => 3])])?.call("add", &[&Value::from("includedInPrice"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.tax_rate.included_in_price"])])?.call("add", &[&Value::from("startDate"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"), &Value::from(php_array!["label" => "sylius.form.tax_rate.start_date", "date_widget" => "single_text", "time_widget" => "single_text", "required" => false])])?.call("add", &[&Value::from("endDate"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"), &Value::from(php_array!["label" => "sylius.form.tax_rate.end_date", "date_widget" => "single_text", "time_widget" => "single_text", "required" => false])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_tax_rate".into())
}
