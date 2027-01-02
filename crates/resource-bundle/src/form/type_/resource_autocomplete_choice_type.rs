//! `ResourceAutocompleteChoiceType`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Type/ResourceAutocompleteChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceAutocompleteChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("protected ServiceRegistryInterface $resourceRepositoryRegistry")
        .setter(
            "__construct(ServiceRegistryInterface $resourceRepositoryRegistry)",
            "resourceRepositoryRegistry",
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    assert::is_instance_of(&[
        &options.item(&Value::from("repository"))?,
        &Value::from(r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"),
    ])?;
    assert::null_or_string(&[&options.item(&Value::from("choice_value"))?])?;
    if !options.item(&Value::from("multiple"))?.is_truthy() {
        builder.call("addModelTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\ResourceToIdentifierTransformer", &[&options.item(&Value::from("repository"))?, &options.item(&Value::from("choice_value"))?])?])?;
    }
    if options.item(&Value::from("multiple"))?.is_truthy() {
        builder.call("addModelTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\RecursiveTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\ResourceToIdentifierTransformer", &[&options.item(&Value::from("repository"))?, &options.item(&Value::from("choice_value"))?])?])?])?.call("addViewTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\CollectionToStringTransformer", &[&Value::from(",")])?])?;
    }
    Ok(Value::Null)
}

/// `buildView()`.
fn build_view(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let options = &args[2];
    view.assign_item(
        "vars",
        &[Some("multiple".into())],
        options.item(&Value::from("multiple"))?,
    )?;
    view.assign_item(
        "vars",
        &[Some("choice_name".into())],
        options.item(&Value::from("choice_name"))?,
    )?;
    view.assign_item(
        "vars",
        &[Some("choice_value".into())],
        options.item(&Value::from("choice_value"))?,
    )?;
    view.assign_item(
        "vars",
        &[Some("placeholder".into())],
        options.item(&Value::from("placeholder"))?,
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setRequired", &[&Value::from(php_array!["resource", "choice_name", "choice_value"])])?.call("setDefaults", &[&Value::from(php_array!["multiple" => false, "error_bubbling" => false, "placeholder" => "", "repository" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
assert::string(&[&options.item(&Value::from("resource"))?])?;
this.get("resourceRepositoryRegistry")?.call("get", &[&options.item(&Value::from("resource"))?])
 }) }])])?.call("setAllowedTypes", &[&Value::from("resource"), &Value::from(php_array!["string"])])?.call("setAllowedTypes", &[&Value::from("multiple"), &Value::from(php_array!["bool"])])?.call("setAllowedTypes", &[&Value::from("choice_name"), &Value::from(php_array!["string"])])?.call("setAllowedTypes", &[&Value::from("choice_value"), &Value::from(php_array!["string"])])?.call("setAllowedTypes", &[&Value::from("placeholder"), &Value::from(php_array!["string"])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\HiddenType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_resource_autocomplete_choice".into())
}
