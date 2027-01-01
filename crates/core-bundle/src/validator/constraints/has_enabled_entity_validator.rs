//! `HasEnabledEntityValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/HasEnabledEntityValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\HasEnabledEntityValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Doctrine\Persistence\ManagerRegistry",
            r"Doctrine\Persistence\ObjectManager",
            "Iterator",
            r"Symfony\Component\PropertyAccess\PropertyAccessorInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ManagerRegistry $registry")
        .property("private PropertyAccessorInterface $accessor")
        .method(
            "__construct(ManagerRegistry $registry, PropertyAccessorInterface $accessor)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .method(
            "private isLastEnabledEntity(array|Iterator $result, object $entity): bool",
            is_last_enabled_entity,
        )
        .method(
            "private getProperObjectManager(?string $manager, object $entity): ObjectManager",
            get_proper_object_manager,
        )
        .method(
            "private validateObjectManager(\
                 ?ObjectManager $objectManager, string $exceptionMessage): void",
            validate_object_manager,
        )
        .method(
            "private ensureEntityHasProvidedEnabledField(\
                 ObjectManager $objectManager, object $entity, string $enabledPropertyPath): \
                 void",
            ensure_entity_has_provided_enabled_field,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("registry", args[0].clone())?;
    this.set("accessor", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        constraint,
        &Value::from(r"Sylius\Bundle\CoreBundle\Validator\Constraints\HasEnabledEntity"),
    ])?;
    assert::object(&[
        value,
        &Value::from("This validator can only be used with objects."),
    ])?;
    let enabled = this
        .get("accessor")?
        .call("getValue", &[value, &constraint.get("enabledPath")?])?;
    if same(&enabled, &Value::from(true)) {
        return Ok(Value::Null);
    }
    let object_manager = this.call(
        "getProperObjectManager",
        &[&constraint.get("objectManager")?, value],
    )?;
    this.call(
        "ensureEntityHasProvidedEnabledField",
        &[&object_manager, value, &constraint.get("enabledPath")?],
    )?;
    let repository = object_manager.call("getRepository", &[&php::class_of(value)])?;
    let results = repository.call(
        &constraint.get("repositoryMethod")?.text()?,
        &[&Value::from(
            php_array![php::key(&constraint.get("enabledPath")?)? => true],
        )],
    )?;
    if results.is_a("Iterator") {
        results.call("rewind", &[])?;
    } else if php::is_array(&[&results])?.is_truthy() {
        php::reset(&[&results])?;
    }
    if this
        .call("isLastEnabledEntity", &[&results, value])?
        .is_truthy()
    {
        let error_path = match constraint.get("errorPath")? {
            Value::Null => constraint.get("enabledPath")?,
            value => value,
        };
        this.get("context")?
            .call("buildViolation", &[&constraint.get("message")?])?
            .call("atPath", &[&error_path])?
            .call("addViolation", &[])?;
    }
    Ok(Value::Null)
}

/// `isLastEnabledEntity()`.
fn is_last_enabled_entity(_: &Value, args: &[Value]) -> Outcome {
    let result = &args[0];
    let entity = &args[1];
    Ok(Value::from(
        !php::is_countable(&[result])?.is_truthy()
            || same(&Value::from(0), &php::count(&[result])?)
            || (same(&Value::from(1), &php::count(&[result])?)
                && same(
                    entity,
                    &if result.is_a("Iterator") {
                        result.call("current", &[])?
                    } else {
                        php::current(&[result])?
                    },
                )),
    ))
}

/// `getProperObjectManager()`.
fn get_proper_object_manager(this: &Value, args: &[Value]) -> Outcome {
    let manager = &args[0];
    let entity = &args[1];
    let mut object_manager = Value::Null;
    if manager.is_truthy() {
        match php::attempt(|| {
            object_manager = this.get("registry")?.call("getManager", &[manager])?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown) if php::is_thrown(&thrown, &["InvalidArgumentException"]) => {
                object_manager = Value::Null;
            }
            Err(thrown) => return Err(thrown),
        }
        this.call(
            "validateObjectManager",
            &[
                &object_manager,
                &php::sprintf(&[
                    &Value::from("Object manager \"%s\" does not exist."),
                    manager,
                ])?,
            ],
        )?;
    } else {
        object_manager = this
            .get("registry")?
            .call("getManagerForClass", &[&php::class_of(entity)])?;
        this.call("validateObjectManager", &[&object_manager, &php::sprintf(&[&Value::from("Unable to find the object manager associated with an entity of class \"%s\"."), &php::class_of(entity)])?])?;
    }
    Ok(object_manager)
}

/// `validateObjectManager()`.
fn validate_object_manager(_: &Value, args: &[Value]) -> Outcome {
    let object_manager = &args[0];
    let exception_message = &args[1];
    if object_manager.is_null() {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\ConstraintDefinitionException",
            &[exception_message],
        )?);
    }
    Ok(Value::Null)
}

/// `ensureEntityHasProvidedEnabledField()`.
fn ensure_entity_has_provided_enabled_field(_: &Value, args: &[Value]) -> Outcome {
    let object_manager = &args[0];
    let entity = &args[1];
    let enabled_property_path = &args[2];
    let class = object_manager.call("getClassMetadata", &[&php::class_of(entity)])?;
    if !class
        .call("hasField", &[enabled_property_path])?
        .is_truthy()
        && !class
            .call("hasAssociation", &[enabled_property_path])?
            .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\Validator\Exception\ConstraintDefinitionException",
            &[&php::sprintf(&[
                &Value::from(
                    "The field '%s' is not mapped by Doctrine, so it cannot be validated.",
                ),
                enabled_property_path,
            ])?],
        )?);
    }
    Ok(Value::Null)
}
