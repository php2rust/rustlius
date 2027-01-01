//! `FixedCollectionType`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Type/FixedCollectionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Type\FixedCollectionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            "Closure",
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
            "private optionalCallableNormalizer(): Closure",
            optional_callable_normalizer,
        )
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    assert::is_iterable(&[&options.item(&Value::from("entries"))?])?;
    for (_, entry) in options.item(&Value::from("entries"))?.pairs()? {
        assert::is_callable(&[&options.item(&Value::from("entry_type"))?])?;
        assert::is_callable(&[&options.item(&Value::from("entry_name"))?])?;
        assert::is_callable(&[&options.item(&Value::from("entry_options"))?])?;
        let entry_type = options.item(&Value::from("entry_type"))?.run(&[&entry])?;
        let entry_name = options.item(&Value::from("entry_name"))?.run(&[&entry])?;
        let entry_options = options
            .item(&Value::from("entry_options"))?
            .run(&[&entry])?;
        builder.call("add", &[&entry_name, &entry_type, &php::array_replace(&[&Value::from(php_array!["property_path" => php::concat(&[&Value::from("["), &entry_name, &Value::from("]")])?, "block_name" => "entry"]), &entry_options])?])?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setRequired", &[&Value::from("entries")])?;
    resolver.call(
        "setAllowedTypes",
        &[
            &Value::from("entries"),
            &Value::from(php_array!["array", "Traversable"]),
        ],
    )?;
    resolver.call("setRequired", &[&Value::from("entry_type")])?;
    resolver.call(
        "setAllowedTypes",
        &[
            &Value::from("entry_type"),
            &Value::from(php_array!["string", "callable"]),
        ],
    )?;
    resolver.call(
        "setNormalizer",
        &[
            &Value::from("entry_type"),
            &this.call("optionalCallableNormalizer", &[])?,
        ],
    )?;
    resolver.call("setRequired", &[&Value::from("entry_name")])?;
    resolver.call(
        "setAllowedTypes",
        &[
            &Value::from("entry_name"),
            &Value::from(php_array!["callable"]),
        ],
    )?;
    resolver.call(
        "setDefault",
        &[
            &Value::from("entry_options"),
            &php::closure(move |_| Ok(Value::from(PhpArray::new()))),
        ],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[
            &Value::from("entry_options"),
            &Value::from(php_array!["array", "callable"]),
        ],
    )?;
    resolver.call(
        "setNormalizer",
        &[
            &Value::from("entry_options"),
            &this.call("optionalCallableNormalizer", &[])?,
        ],
    )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_fixed_collection".into())
}

/// `optionalCallableNormalizer()`.
fn optional_callable_normalizer(_: &Value, _: &[Value]) -> Outcome {
    Ok(php::closure(move |args| {
        let value = &args[1];
        if php::is_callable(&[value])?.is_truthy() {
            return Ok(value.clone());
        }
        Ok({
            let value = value.clone();
            php::closure(move |_| Ok(value.clone()))
        })
    }))
}
