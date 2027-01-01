//! `LoadMetadataSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ReviewBundle/Doctrine/ORM/Subscriber/LoadMetadataSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ReviewBundle\Doctrine\ORM\Subscriber\LoadMetadataSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Doctrine\Common\EventSubscriber"])
        .import(&[
            r"Doctrine\ORM\Event\LoadClassMetadataEventArgs",
            r"Doctrine\ORM\Mapping\ClassMetadata",
        ])
        .property("private array $subjects")
        .method("__construct(array $subjects)", constructor)
        .method("getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "loadClassMetadata(LoadClassMetadataEventArgs $eventArguments): void",
            load_class_metadata,
        )
        .method(
            "private createSubjectMapping(\
                 string $reviewableEntity, string $subject, ClassMetadata \
                 $reviewableEntityMetadata): array",
            create_subject_mapping,
        )
        .method(
            "private createReviewerMapping(\
                 string $reviewerEntity, ClassMetadata $reviewerEntityMetadata): array",
            create_reviewer_mapping,
        )
        .method(
            "private createReviewsMapping(string $reviewEntity): array",
            create_reviews_mapping,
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
    let event_arguments = &args[0];
    let metadata = event_arguments.call("getClassMetadata", &[])?;
    let metadata_factory = event_arguments
        .call("getEntityManager", &[])?
        .call("getMetadataFactory", &[])?;
    for (subject, class) in this.get("subjects")?.pairs()? {
        if same(
            &class
                .item(&Value::from("review"))?
                .item(&Value::from("classes"))?
                .item(&Value::from("model"))?,
            &metadata.call("getName", &[])?,
        ) {
            if !metadata
                .call("hasAssociation", &[&Value::from("reviewSubject")])?
                .is_truthy()
            {
                let reviewable_entity = class.item(&Value::from("subject"))?;
                let reviewable_entity_metadata =
                    metadata_factory.call("getMetadataFor", &[&reviewable_entity])?;
                metadata.call(
                    "mapManyToOne",
                    &[&this.call(
                        "createSubjectMapping",
                        &[&reviewable_entity, &subject, &reviewable_entity_metadata],
                    )?],
                )?;
            }
            if !metadata
                .call("hasAssociation", &[&Value::from("author")])?
                .is_truthy()
            {
                let reviewer_entity = class
                    .item(&Value::from("reviewer"))?
                    .item(&Value::from("classes"))?
                    .item(&Value::from("model"))?;
                let reviewer_entity_metadata =
                    metadata_factory.call("getMetadataFor", &[&reviewer_entity])?;
                metadata.call(
                    "mapManyToOne",
                    &[&this.call(
                        "createReviewerMapping",
                        &[&reviewer_entity, &reviewer_entity_metadata],
                    )?],
                )?;
            }
        }
        if same(
            &class.item(&Value::from("subject"))?,
            &metadata.call("getName", &[])?,
        ) && !metadata
            .call("hasAssociation", &[&Value::from("reviews")])?
            .is_truthy()
        {
            let review_entity = class
                .item(&Value::from("review"))?
                .item(&Value::from("classes"))?
                .item(&Value::from("model"))?;
            metadata.call(
                "mapOneToMany",
                &[&this.call("createReviewsMapping", &[&review_entity])?],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `createSubjectMapping()`.
fn create_subject_mapping(_: &Value, args: &[Value]) -> Outcome {
    let reviewable_entity = &args[0];
    let subject = &args[1];
    let reviewable_entity_metadata = &args[2];
    Ok(Value::from(
        php_array!["fieldName" => "reviewSubject", "targetEntity" => reviewable_entity.clone(), "inversedBy" => "reviews", "joinColumns" => Value::from(php_array![Value::from(php_array!["name" => php::concat(&[subject, &Value::from("_id")])?, "referencedColumnName" => match reviewable_entity_metadata.get("fieldMappings")?.item(&Value::from("id"))?.item(&Value::from("columnName"))? { Value::Null => reviewable_entity_metadata.get("fieldMappings")?.item(&Value::from("id"))?.item(&Value::from("fieldName"))?, value => value }, "nullable" => false, "onDelete" => "CASCADE"])])],
    ))
}

/// `createReviewerMapping()`.
fn create_reviewer_mapping(_: &Value, args: &[Value]) -> Outcome {
    let reviewer_entity = &args[0];
    let reviewer_entity_metadata = &args[1];
    Ok(Value::from(
        php_array!["fieldName" => "author", "targetEntity" => reviewer_entity.clone(), "joinColumns" => Value::from(php_array![Value::from(php_array!["name" => "author_id", "referencedColumnName" => match reviewer_entity_metadata.get("fieldMappings")?.item(&Value::from("id"))?.item(&Value::from("columnName"))? { Value::Null => reviewer_entity_metadata.get("fieldMappings")?.item(&Value::from("id"))?.item(&Value::from("fieldName"))?, value => value }, "nullable" => false, "onDelete" => "CASCADE"])]), "cascade" => Value::from(php_array!["persist"])],
    ))
}

/// `createReviewsMapping()`.
fn create_reviews_mapping(_: &Value, args: &[Value]) -> Outcome {
    let review_entity = &args[0];
    Ok(Value::from(
        php_array!["fieldName" => "reviews", "targetEntity" => review_entity.clone(), "mappedBy" => "reviewSubject", "cascade" => Value::from(php_array!["all"])],
    ))
}
