//! `DefaultFormBuilder`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Doctrine/ORM/Form/Builder/DefaultFormBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\Form\Builder\DefaultFormBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Form\Builder\DefaultFormBuilderInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\ORM\Mapping\ClassMetadata",
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private EntityManagerInterface $entityManager")
        .setter(
            "__construct(EntityManagerInterface $entityManager)",
            "entityManager",
        )
        .method(
            "build(\
                 MetadataInterface $metadata, FormBuilderInterface $formBuilder, array \
                 $options): void",
            build,
        )
        .method(
            "private doBuild(\
                 ClassMetadata $classMetadata, FormBuilderInterface $formBuilder): void",
            do_build,
        )
        .register();
}

/// `build()`.
fn build(this: &Value, args: &[Value]) -> Outcome {
    let metadata = &args[0];
    let form_builder = &args[1];
    let class_metadata = this.get("entityManager")?.call(
        "getClassMetadata",
        &[&metadata.call("getClass", &[&Value::from("model")])?],
    )?;
    if ops::less(
        &Value::from(1),
        &php::count(&[&class_metadata.get("identifier")?])?,
    ) {
        return Err(php::exception(
            "RuntimeException",
            &[&Value::from(
                "The default form factory does not support entity classes with multiple \
                 primary keys.",
            )],
        )?);
    }
    this.call("doBuild", &[&class_metadata, form_builder])?;
    Ok(Value::Null)
}

/// `doBuild()`.
fn do_build(this: &Value, args: &[Value]) -> Outcome {
    let class_metadata = &args[0];
    let form_builder = &args[1];
    let mut fields = class_metadata.get("fieldNames")?;
    if !class_metadata.call("isIdentifierNatural", &[])?.is_truthy() {
        fields = php::array_diff(&[&fields, &class_metadata.get("identifier")?])?;
    }
    for (_, field_name) in fields.pairs()? {
        let mut options = Value::from(PhpArray::new());
        if !same(
            &php::strpos(&[&field_name, &Value::from(".")])?,
            &Value::from(false),
        ) {
            continue;
        }
        if php::in_array(&[
            &field_name,
            &Value::from(php_array!["createdAt", "updatedAt"]),
            &Value::from(true),
        ])?
        .is_truthy()
        {
            continue;
        }
        if same(
            &Value::from("datetime"),
            &class_metadata.call("getTypeOfField", &[&field_name])?,
        ) {
            options = Value::from(php_array!["widget" => "single_text"]);
        }
        form_builder.call("add", &[&field_name, &Value::Null, &options])?;
    }
    for (field_name, embedded_mapping) in class_metadata.get("embeddedClasses")?.pairs()? {
        let nested_form_builder = form_builder.call("create", &[&field_name, &Value::Null, &Value::from(php_array!["data_class" => embedded_mapping.item(&Value::from("class"))?, "compound" => true])])?;
        assert::string_not_empty(&[&embedded_mapping.item(&Value::from("class"))?])?;
        this.call(
            "doBuild",
            &[
                &this.get("entityManager")?.call(
                    "getClassMetadata",
                    &[&embedded_mapping.item(&Value::from("class"))?],
                )?,
                &nested_form_builder,
            ],
        )?;
        form_builder.call("add", &[&nested_form_builder])?;
    }
    for (field_name, association_mapping) in class_metadata
        .call("getAssociationMappings", &[])?
        .pairs()?
    {
        if !same(
            &Value::from(4),
            &association_mapping.item(&Value::from("type"))?,
        ) {
            form_builder.call(
                "add",
                &[
                    &field_name,
                    &Value::Null,
                    &Value::from(php_array!["choice_label" => "id"]),
                ],
            )?;
        }
    }
    Ok(Value::Null)
}
