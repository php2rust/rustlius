//! `ResourceToIdentifierTransformer`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/DataTransformer/ResourceToIdentifierTransformer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\ResourceToIdentifierTransformer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataTransformerInterface"])
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("private RepositoryInterface $repository")
        .property("private string $identifier")
        .method(
            "__construct(RepositoryInterface $repository, ?string $identifier = null)",
            constructor,
        )
        .method("transform(mixed $value): mixed", transform)
        .method(
            "reverseTransform(mixed $value): ?ResourceInterface",
            reverse_transform,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let repository = &args[0];
    let identifier = &args[1];
    this.set("repository", repository.clone())?;
    this.set(
        "identifier",
        match identifier.clone() {
            Value::Null => "id".into(),
            value => value,
        },
    )?;
    Ok(Value::Null)
}

/// `transform()`.
fn transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() {
        return Ok(Value::Null);
    }
    assert::is_instance_of(&[value, &this.get("repository")?.call("getClassName", &[])?])?;
    call_static(
        r"Symfony\Component\PropertyAccess\PropertyAccess",
        "createPropertyAccessor",
        &[],
    )?
    .call("getValue", &[value, &this.get("identifier")?])
}

/// `reverseTransform()`.
fn reverse_transform(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if value.is_null() {
        return Ok(Value::Null);
    }
    let resource = this.get("repository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array![php::key(&this.get("identifier")?)? => value.clone()],
        )],
    )?;
    if resource.is_null() {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\TransformationFailedException",
            &[&php::sprintf(&[
                &Value::from("Object \"%s\" with identifier \"%s\"=\"%s\" does not exist."),
                &this.get("repository")?.call("getClassName", &[])?,
                &this.get("identifier")?,
                value,
            ])?],
        )?);
    }
    Ok(resource)
}
