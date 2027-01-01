//! `DefaultResourceType`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Type/DefaultResourceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Type\DefaultResourceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private RegistryInterface $metadataRegistry")
        .property("private ServiceRegistryInterface $formBuilderRegistry")
        .method(
            "__construct(\
                 RegistryInterface $metadataRegistry, ServiceRegistryInterface \
                 $formBuilderRegistry)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let metadata_registry = &args[0];
    let form_builder_registry = &args[1];
    this.set("metadataRegistry", metadata_registry.clone())?;
    this.set("formBuilderRegistry", form_builder_registry.clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    assert::string(&[&options.item(&Value::from("data_class"))?])?;
    let metadata = this
        .get("metadataRegistry")?
        .call("getByClass", &[&options.item(&Value::from("data_class"))?])?;
    let driver = metadata.call("getDriver", &[])?;
    assert::not_false(&[
        &driver,
        &php::sprintf(&[
            &Value::from(
                "Form \"%s\" cannot be used with no driver configured on the resource \"%s\". \
                 Please define a form.",
            ),
            &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\DefaultResourceType"),
            &metadata.call("getAlias", &[])?,
        ])?,
    ])?;
    let form_builder = this.get("formBuilderRegistry")?.call("get", &[&driver])?;
    form_builder.call("build", &[&metadata, builder, options])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_resource".into())
}
