//! `AssociationHydrator`.
//!
//! Upstream: sylius-labs/association-hydrator src/AssociationHydrator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"SyliusLabs\AssociationHydrator\AssociationHydrator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\Persistence\Mapping\ClassMetadata",
            r"Symfony\Component\PropertyAccess\PropertyAccessor",
        ])
        .property("private $entityManager")
        .property("private $classMetadata")
        .property("private $propertyAccessor")
        .method(
            "__construct(\
                 EntityManagerInterface $entityManager, ClassMetadata $classMetadata, \
                 ?PropertyAccessor $propertyAccessor = null)",
            constructor,
        )
        .method(
            "hydrateAssociations($subjects, iterable $associationsPaths): void",
            hydrate_associations,
        )
        .method(
            "hydrateAssociation($subjects, string $associationPath): void",
            hydrate_association,
        )
        .method(
            "private normalizeSubject($subject): array",
            normalize_subject,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let entity_manager = &args[0];
    let class_metadata = &args[1];
    let property_accessor = &args[2];
    this.set("entityManager", entity_manager.clone())?;
    this.set("classMetadata", class_metadata.clone())?;
    this.set(
        "propertyAccessor",
        match property_accessor.clone() {
            Value::Null => construct(r"Symfony\Component\PropertyAccess\PropertyAccessor", &[])?,
            value => value,
        },
    )?;
    Ok(Value::Null)
}

/// `hydrateAssociations()`.
fn hydrate_associations(this: &Value, args: &[Value]) -> Outcome {
    let subjects = &args[0];
    let associations_paths = &args[1];
    for (_, association_path) in associations_paths.pairs()? {
        this.call("hydrateAssociation", &[subjects, &association_path])?;
    }
    Ok(Value::Null)
}

/// `hydrateAssociation()`.
fn hydrate_association(this: &Value, args: &[Value]) -> Outcome {
    let mut subjects = args[0].clone();
    let association_path = &args[1];
    subjects = this.call("normalizeSubject", &[&subjects])?;
    if same(&Value::from(PhpArray::new()), &subjects) {
        return Ok(Value::Null);
    }
    let mut initial_associations = php::explode(&[&Value::from("."), association_path])?;
    let final_association = php::array_pop(&mut initial_associations, &[])?;
    let mut class_metadata = this.get("classMetadata")?;
    for (_, initial_association) in initial_associations.pairs()? {
        subjects = php::array_reduce(&[
            &subjects,
            &{
                let this = this.clone();
                let initial_association = initial_association.clone();
                php::closure(move |args| {
                    let this = &this;
                    let accumulator = &args[0];
                    let mut subject = args[1].clone();
                    subject = this
                        .get("propertyAccessor")?
                        .call("getValue", &[&subject, &initial_association])?;
                    php::array_merge(&[accumulator, &this.call("normalizeSubject", &[&subject])?])
                })
            },
            &Value::from(PhpArray::new()),
        ])?;
        if same(&Value::from(PhpArray::new()), &subjects) {
            return Ok(Value::Null);
        }
        class_metadata = this.get("entityManager")?.call(
            "getClassMetadata",
            &[&class_metadata.call("getAssociationTargetClass", &[&initial_association])?],
        )?;
    }
    subjects = php::array_map(&[
        &Value::from(php_array![
            this.get("entityManager")?.call("getUnitOfWork", &[])?,
            "getEntityIdentifier"
        ]),
        &subjects,
    ])?;
    this.get("entityManager")?
        .call("createQueryBuilder", &[])?
        .call("select", &[&Value::from("PARTIAL subject.{id}")])?
        .call("addSelect", &[&Value::from("associations")])?
        .call(
            "from",
            &[&class_metadata.get("name")?, &Value::from("subject")],
        )?
        .call(
            "leftJoin",
            &[
                &php::sprintf(&[&Value::from("subject.%s"), &final_association])?,
                &Value::from("associations"),
            ],
        )?
        .call("where", &[&Value::from("subject IN (:subjects)")])?
        .call(
            "setParameter",
            &[
                &Value::from("subjects"),
                &php::array_unique(&[&subjects, &Value::from(0)])?,
            ],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    Ok(Value::Null)
}

/// `normalizeSubject()`.
fn normalize_subject(_: &Value, args: &[Value]) -> Outcome {
    let mut subject = args[0].clone();
    if subject.is_a(r"Doctrine\Common\Collections\Collection") {
        subject = subject.call("toArray", &[])?;
    }
    if !php::is_array(&[&subject])?.is_truthy() {
        subject = Value::from(php_array![subject.clone()]);
    }
    php::array_filter(&[&subject])
}
