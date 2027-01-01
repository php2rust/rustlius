//! `LoadMetadataSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Doctrine/ORM/Subscriber/LoadMetadataSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AttributeBundle\Doctrine\ORM\Subscriber\LoadMetadataSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Doctrine\Common\EventSubscriber"])
        .import(&[
            r"Doctrine\ORM\Event\LoadClassMetadataEventArgs",
            r"Doctrine\ORM\Mapping\ClassMetadata",
            r"Doctrine\ORM\Mapping\ClassMetadataFactory",
        ])
        .property("private array $subjects")
        .method("__construct(array $subjects)", constructor)
        .method("getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "loadClassMetadata(LoadClassMetadataEventArgs $eventArgs): void",
            load_class_metadata,
        )
        .method(
            "private mapSubjectOnAttributeValue(\
                 string $subject, string $subjectClass, ClassMetadata $metadata, \
                 ClassMetadataFactory $metadataFactory): void",
            map_subject_on_attribute_value,
        )
        .method(
            "private mapAttributeOnAttributeValue(\
                 string $attributeClass, ClassMetadata $metadata, ClassMetadataFactory \
                 $metadataFactory): void",
            map_attribute_on_attribute_value,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("subjects", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["loadClassMetadata"]))
}

/// `loadClassMetadata()`.
fn load_class_metadata(this: &Value, args: &[Value]) -> Outcome {
    let event_args = &args[0];
    let metadata = event_args.call("getClassMetadata", &[])?;
    let metadata_factory = event_args
        .call("getEntityManager", &[])?
        .call("getMetadataFactory", &[])?;
    for (subject, class) in this.get("subjects")?.pairs()? {
        if same(
            &class
                .item(&Value::from("attribute_value"))?
                .item(&Value::from("classes"))?
                .item(&Value::from("model"))?,
            &metadata.call("getName", &[])?,
        ) {
            this.call(
                "mapSubjectOnAttributeValue",
                &[
                    &subject,
                    &class.item(&Value::from("subject"))?,
                    &metadata,
                    &metadata_factory,
                ],
            )?;
            this.call(
                "mapAttributeOnAttributeValue",
                &[
                    &class
                        .item(&Value::from("attribute"))?
                        .item(&Value::from("classes"))?
                        .item(&Value::from("model"))?,
                    &metadata,
                    &metadata_factory,
                ],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `mapSubjectOnAttributeValue()`.
fn map_subject_on_attribute_value(_: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let subject_class = &args[1];
    let metadata = &args[2];
    let metadata_factory = &args[3];
    if metadata
        .call("hasAssociation", &[&Value::from("subject")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let target_entity_metadata = metadata_factory.call("getMetadataFor", &[subject_class])?;
    let subject_mapping = Value::from(
        php_array!["fieldName" => "subject", "targetEntity" => subject_class.clone(), "inversedBy" => "attributes", "joinColumns" => Value::from(php_array![Value::from(php_array!["name" => php::concat(&[subject, &Value::from("_id")])?, "referencedColumnName" => match target_entity_metadata.get("fieldMappings")?.item(&Value::from("id"))?.item(&Value::from("columnName"))? { Value::Null => target_entity_metadata.get("fieldMappings")?.item(&Value::from("id"))?.item(&Value::from("fieldName"))?, value => value }, "nullable" => false, "onDelete" => "CASCADE"])])],
    );
    metadata.call("mapManyToOne", &[&subject_mapping])?;
    Ok(Value::Null)
}

/// `mapAttributeOnAttributeValue()`.
fn map_attribute_on_attribute_value(_: &Value, args: &[Value]) -> Outcome {
    let attribute_class = &args[0];
    let metadata = &args[1];
    let metadata_factory = &args[2];
    if metadata
        .call("hasAssociation", &[&Value::from("attribute")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let attribute_metadata = metadata_factory.call("getMetadataFor", &[attribute_class])?;
    let attribute_mapping = Value::from(
        php_array!["fieldName" => "attribute", "targetEntity" => attribute_class.clone(), "joinColumns" => Value::from(php_array![Value::from(php_array!["name" => "attribute_id", "referencedColumnName" => match attribute_metadata.get("fieldMappings")?.item(&Value::from("id"))?.item(&Value::from("columnName"))? { Value::Null => attribute_metadata.get("fieldMappings")?.item(&Value::from("id"))?.item(&Value::from("fieldName"))?, value => value }, "nullable" => false])])],
    );
    metadata.call("mapManyToOne", &[&attribute_mapping])?;
    Ok(Value::Null)
}
