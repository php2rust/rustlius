//! `ResourceToIdentifierType`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Type/ResourceToIdentifierType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceToIdentifierType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private RepositoryInterface $repository")
        .property("private MetadataInterface $metadata")
        .method(
            "__construct(RepositoryInterface $repository, MetadataInterface $metadata)",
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
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let repository = &args[0];
    let metadata = &args[1];
    this.set("repository", repository.clone())?;
    this.set("metadata", metadata.clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    let identifier = options.item(&Value::from("identifier"))?;
    assert::null_or_string(&[&identifier])?;
    builder.call(
        "addModelTransformer",
        &[&construct(
            r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\ResourceToIdentifierTransformer",
            &[&this.get("repository")?, &identifier],
        )?],
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call(
            "setDefaults",
            &[&Value::from(php_array!["identifier" => "id"])],
        )?
        .call(
            "setAllowedTypes",
            &[&Value::from("identifier"), &Value::from("string")],
        )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Bridge\Doctrine\Form\Type\EntityType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(this: &Value, _: &[Value]) -> Outcome {
    php::sprintf(&[
        &Value::from("%s_%s_to_identifier"),
        &this.get("metadata")?.call("getApplicationName", &[])?,
        &this.get("metadata")?.call("getName", &[])?,
    ])
}
