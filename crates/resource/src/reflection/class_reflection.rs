//! `ClassReflection`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Reflection/ClassReflection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Reflection\ClassReflection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static getResourcesByPaths(array $paths): iterable",
            get_resources_by_paths,
        )
        .method(
            "static getResourcesByPath(string $path): iterable",
            get_resources_by_path,
        )
        .method(
            "static getClassAttributes(string $className, ?string $attributeName = null): array",
            get_class_attributes,
        )
        .register();
}

/// `getResourcesByPaths()`.
fn get_resources_by_paths(_: &Value, args: &[Value]) -> Outcome {
    let paths = &args[0];
    let mut yielded = Value::from(PhpArray::new());
    php::trigger_deprecation(&[
        &Value::from("sylius/resource-bundle"),
        &Value::from("1.14"),
        &Value::from("The method \"%s\" is deprecated, use \"%s::%s\" instead."),
        &Value::from(r"Sylius\Resource\Reflection\ClassReflection::getResourcesByPaths"),
        &Value::from(r"Sylius\Resource\Reflection\ReflectionClassRecursiveIterator"),
        &Value::from("getReflectionClassesFromDirectories"),
    ])?;
    for (_, reflection_class) in call_static(
        r"Sylius\Resource\Reflection\ReflectionClassRecursiveIterator",
        "getReflectionClassesFromDirectories",
        &[paths],
    )?
    .pairs()?
    {
        php::assign(
            &mut yielded,
            &[None],
            reflection_class.call("getName", &[])?,
        )?;
    }
    Ok(yielded)
}

/// `getResourcesByPath()`.
fn get_resources_by_path(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let mut yielded = Value::from(PhpArray::new());
    php::trigger_deprecation(&[
        &Value::from("sylius/resource-bundle"),
        &Value::from("1.14"),
        &Value::from("The method \"%s\" is deprecated, use \"%s::%s\" instead."),
        &Value::from(r"Sylius\Resource\Reflection\ClassReflection::getResourcesByPath"),
        &Value::from(r"Sylius\Resource\Reflection\ReflectionClassRecursiveIterator"),
        &Value::from("getReflectionClassesFromDirectories"),
    ])?;
    for (_, reflection_class) in call_static(
        r"Sylius\Resource\Reflection\ReflectionClassRecursiveIterator",
        "getReflectionClassesFromDirectories",
        &[&Value::from(php_array![path.clone()])],
    )?
    .pairs()?
    {
        php::assign(
            &mut yielded,
            &[None],
            reflection_class.call("getName", &[])?,
        )?;
    }
    Ok(yielded)
}

/// `getClassAttributes()`.
fn get_class_attributes(_: &Value, args: &[Value]) -> Outcome {
    let class_name = &args[0];
    let attribute_name = &args[1];
    let reflection_class = construct("ReflectionClass", &[class_name])?;
    reflection_class.call("getAttributes", &[attribute_name])
}
