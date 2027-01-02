//! `CursorPagerNormalizer`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/Serializer/Normalizer/CursorPagerNormalizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"BabDev\PagerfantaBundle\Serializer\Normalizer\CursorPagerNormalizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Symfony\Component\Serializer\Normalizer\NormalizerInterface",
            r"Symfony\Component\Serializer\Normalizer\NormalizerAwareInterface",
        ])
        .uses(symfony_objects::serializer::normalizer_aware)
        .import(&[r"Pagerfanta\Cursor\CursorEncoderInterface"])
        .property("private readonly CursorEncoderInterface $cursorEncoder")
        .method(
            "__construct(CursorEncoderInterface $cursorEncoder)",
            constructor,
        )
        .method(
            "normalize(mixed $object, ?string $format = null, array $context = []): array",
            normalize,
        )
        .method(
            "supportsNormalization(\
                 mixed $data, ?string $format = null, array $context = []): bool",
            supports_normalization,
        )
        .method(
            "getSupportedTypes(?string $format): array",
            get_supported_types,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cursorEncoder", args[0].clone())?;
    Ok(Value::Null)
}

/// `normalize()`.
fn normalize(this: &Value, args: &[Value]) -> Outcome {
    let object = &args[0];
    let format = &args[1];
    let context = &args[2];
    if !object.is_a(r"Pagerfanta\CursorPagerInterface") {
        return Err(php::exception(
            r"Symfony\Component\Serializer\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The object must be an instance of \"%s\"."),
                &Value::from(r"Pagerfanta\CursorPagerInterface"),
            ])?],
        )?);
    }
    let mut items = object.call("getCurrentPageResults", &[])?;
    if php::array_key_exists(&[&Value::from("pagerfanta_preserve_keys"), context])?.is_truthy() {
        let preserve_keys = context.item(&Value::from("pagerfanta_preserve_keys"))?;
        if !php::is_bool(&[&preserve_keys])?.is_truthy() && !preserve_keys.is_null() {
            return Err(php::exception(
                r"Symfony\Component\Serializer\Exception\LogicException",
                &[&php::sprintf(&[
                    &Value::from(
                        "The \"%s\" context key must be a boolean value or null, \"%s\" given.",
                    ),
                    &Value::from("pagerfanta_preserve_keys"),
                    &php::get_debug_type(&[&preserve_keys])?,
                ])?],
            )?);
        }
        if !preserve_keys.is_null() {
            if php::is_array(&[&items])?.is_truthy() {
                items = construct("ArrayIterator", &[&items])?;
            }
            items = php::iterator_to_array(&[&items, &preserve_keys])?;
        }
    }
    let mut pagination = Value::from(
        php_array!["per_page" => object.call("getMaxPerPage", &[])?, "has_previous_page" => object.call("hasPreviousPage", &[])?, "has_next_page" => object.call("hasNextPage", &[])?, "previous_cursor" => if object.call("hasPreviousPage", &[])?.is_truthy() { this.get("cursorEncoder")?.call("encode", &[&object.call("getPreviousPosition", &[])?.get("cursor")?])? } else { Value::Null }, "next_cursor" => if object.call("hasNextPage", &[])?.is_truthy() { this.get("cursorEncoder")?.call("encode", &[&object.call("getNextPosition", &[])?.get("cursor")?])? } else { Value::Null }],
    );
    if object.is_a(r"Pagerfanta\CountablePagerInterface") {
        php::assign(
            &mut pagination,
            &[Some("total_items".into())],
            object.call("getNbResults", &[])?,
        )?;
    }
    Ok(Value::from(
        php_array!["items" => this.get("normalizer")?.call("normalize", &[&items, format, context])?, "pagination" => pagination.clone()],
    ))
}

/// `supportsNormalization()`.
fn supports_normalization(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    Ok(Value::from(data.is_a(r"Pagerfanta\CursorPagerInterface")))
}

/// `getSupportedTypes()`.
fn get_supported_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array![r"Pagerfanta\CursorPagerInterface" => true, r"Pagerfanta\CursorPagerfanta" => true, r"Pagerfanta\CountableCursorPagerfanta" => true],
    ))
}
