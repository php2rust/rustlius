//! `ChannelType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ChannelBundle/Form/Type/ChannelType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ChannelBundle\Form\Type\ChannelType";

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
    builder
        .call(
            "addEventSubscriber",
            &[&construct(
                r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber",
                &[],
            )?],
        )?
        .call(
            "add",
            &[
                &Value::from("name"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.channel.name"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("description"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextareaType"),
                &Value::from(
                    php_array!["label" => "sylius.form.channel.description", "required" => false],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("enabled"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"),
                &Value::from(
                    php_array!["label" => "sylius.form.channel.enabled", "required" => false],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("hostname"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(
                    php_array!["label" => "sylius.form.channel.hostname", "required" => false],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("color"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ColorType"),
                &Value::from(
                    php_array!["label" => "sylius.form.channel.color", "required" => false],
                ),
            ],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_channel".into())
}
