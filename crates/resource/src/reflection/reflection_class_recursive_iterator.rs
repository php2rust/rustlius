//! `ReflectionClassRecursiveIterator`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Reflection/ReflectionClassRecursiveIterator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Reflection\ReflectionClassRecursiveIterator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method("private __construct()", constructor)
        .method(
            "static getReflectionClassesFromDirectories(\
                 array $directories, string $ignoreRegex = ''): array",
            get_reflection_classes_from_directories,
        )
        .register();
}

/// `__construct()`.
fn constructor(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `getReflectionClassesFromDirectories()`: an empty list, because a program
/// has no directories with PHP classes. The resources of an application are
/// in the configuration `sylius_resource.resources`.
fn get_reflection_classes_from_directories(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(PhpArray::new()))
}
