//! `ArchivableType`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Type/ArchivableType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\Type\ArchivableType";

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
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder
        .call(
            "add",
            &[
                &Value::from("archivedAt"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateTimeType"),
            ],
        )?
        .call(
            "addEventListener",
            &[
                &Value::from("form.submit"),
                &php::closure(move |args| {
                    let event = &args[0];
                    let archivable = event.call("getData", &[])?;
                    let mut archived_at = Value::Null;
                    if archivable.call("getArchivedAt", &[])?.is_null() {
                        archived_at = construct("DateTime", &[])?;
                    }
                    archivable.call("setArchivedAt", &[&archived_at])?;
                    event.call("setData", &[&archivable])?;
                    Ok(Value::Null)
                }),
            ],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_archivable".into())
}
