//! `ProductOptionValueCollectionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductOptionValueCollectionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductOptionValueCollectionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Product\Model\ProductOptionInterface",
            r"Sylius\Component\Product\Model\ProductOptionValueInterface",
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
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private assertOptionsAreValid(array $options): void",
            assert_options_are_valid,
        )
        .method(
            "private getDefaultDataOption(\
                 ProductOptionInterface $option, Collection $data): \
                 ?ProductOptionValueInterface",
            get_default_data_option,
        )
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call("assertOptionsAreValid", &[options])?;
    for (i, option) in options.item(&Value::from("options"))?.pairs()? {
        if !option.is_a(r"Sylius\Component\Product\Model\ProductOptionInterface") {
            return Err(php::exception(
                r"Symfony\Component\Form\Exception\InvalidConfigurationException",
                &[&php::sprintf(&[
                    &Value::from("Each object passed as option list must implement \"%s\""),
                    &Value::from(r"Sylius\Component\Product\Model\ProductOptionInterface"),
                ])?],
            )?);
        }
        builder.call("add", &[&php::strval(&option.call("getCode", &[])?)?, &Value::from(r"Sylius\Bundle\ProductBundle\Form\Type\ProductOptionValueChoiceType"), &Value::from(php_array!["label" => match option.call("getName", &[])? { value if value.is_truthy() => value, _ => option.call("getCode", &[])? }, "option" => option.clone(), "data" => this.call("getDefaultDataOption", &[&option, &options.item(&Value::from("data"))?])?, "property_path" => php::concat(&[&Value::from("["), &i, &Value::from("]")])?, "block_name" => "entry"])])?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call(
        "setDefaults",
        &[&Value::from(php_array!["options" => Value::Null])],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_option_value_collection".into())
}

/// `assertOptionsAreValid()`.
fn assert_options_are_valid(_: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    assert::is_true(&[
        &Value::from(
            options.has_item(&Value::from("options"))?
                && php::is_iterable(&[&options.item(&Value::from("options"))?])?.is_truthy(),
        ),
        &Value::from(
            "array or (\\Traversable and \\ArrayAccess) of \
                 \"Sylius\\Component\\Product\\Model\\ProductOptionInterface\" must be passed \
                 to collection",
        ),
    ])?;
    Ok(Value::Null)
}

/// `getDefaultDataOption()`.
fn get_default_data_option(_: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    let data = &args[1];
    for (_, default_option) in data.pairs()? {
        if same(
            &default_option
                .call("getOption", &[])?
                .call("getCode", &[])?,
            &option.call("getCode", &[])?,
        ) {
            return Ok(default_option);
        }
    }
    Ok(Value::Null)
}
