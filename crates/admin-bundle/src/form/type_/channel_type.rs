//! `ChannelType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/ChannelType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\ChannelType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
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
                &Value::from("menuTaxon"),
                &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\TaxonAutocompleteType"),
                &Value::from(
                    php_array!["label" => "sylius.form.channel.menu_taxon", "multiple" => false],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("channelPriceHistoryConfig"),
                &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\ChannelPriceHistoryConfigType"),
                &Value::from(php_array!["label" => false, "required" => false]),
            ],
        )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ChannelBundle\Form\Type\ChannelType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_channel".into())
}
