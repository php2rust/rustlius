//! `PagerfantaNormalizer`.
//!
//! Upstream: babdev/pagerfanta-bundle/src/Serializer/Normalizer/PagerfantaNormalizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"BabDev\PagerfantaBundle\Serializer\Normalizer\PagerfantaNormalizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Symfony\Component\Serializer\Normalizer\NormalizerInterface",
            r"Symfony\Component\Serializer\Normalizer\NormalizerAwareInterface",
        ])
        .uses(symfony_objects::serializer::normalizer_aware)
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

/// `normalize()`.
fn normalize(this: &Value, args: &[Value]) -> Outcome {
    let object = &args[0];
    let format = &args[1];
    let context = &args[2];
    if !object.is_a(r"Pagerfanta\PagerfantaInterface") {
        return Err(php::exception(
            r"Symfony\Component\Serializer\Exception\InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The object must be an instance of \"%s\"."),
                &Value::from(r"Pagerfanta\PagerfantaInterface"),
            ])?],
        )?);
    }
    let mut items = object.call("getIterator", &[])?;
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
    Ok(Value::from(
        php_array!["items" => this.get("normalizer")?.call("normalize", &[&items, format, context])?, "pagination" => Value::from(php_array!["current_page" => object.call("getCurrentPage", &[])?, "has_previous_page" => object.call("hasPreviousPage", &[])?, "has_next_page" => object.call("hasNextPage", &[])?, "per_page" => object.call("getMaxPerPage", &[])?, "total_items" => object.call("getNbResults", &[])?, "total_pages" => object.call("getNbPages", &[])?])],
    ))
}

/// `supportsNormalization()`.
fn supports_normalization(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    Ok(Value::from(data.is_a(r"Pagerfanta\PagerfantaInterface")))
}

/// `getSupportedTypes()`.
fn get_supported_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array![r"Pagerfanta\PagerfantaInterface" => true, r"Pagerfanta\Pagerfanta" => true],
    ))
}
