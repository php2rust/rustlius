//! `ImageType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/ImageType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\ImageType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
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
    builder
        .call(
            "add",
            &[
                &Value::from("type"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.image.type", "required" => false]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("file"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\FileType"),
                &Value::from(php_array!["label" => "sylius.form.image.file"]),
            ],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_image".into())
}
