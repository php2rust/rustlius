//! `PhpFileResourceExtractor`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Extractor/PhpFileResourceExtractor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Extractor\PhpFileResourceExtractor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Resource\Metadata\Extractor\AbstractResourceExtractor")
        .import(&["Closure"])
        .method(
            "protected extractFromPath(string $path): void",
            extract_from_path,
        )
        .method(
            "private getPHPFileClosure(string $filePath): Closure",
            get_php_file_closure,
        )
        .register();
}

/// `extractFromPath()`.
fn extract_from_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let resource = this.call("getPHPFileClosure", &[path])?.run(&[])?;
    if !resource.is_a(r"Sylius\Resource\Metadata\ResourceMetadata") {
        return Ok(Value::Null);
    }
    let resource_reflection = construct("ReflectionClass", &[&resource])?;
    for (_, property) in resource_reflection.call("getProperties", &[])?.pairs()? {
        property.call("setAccessible", &[&Value::from(true)])?;
        let resolved_value = this.call("resolve", &[&property.call("getValue", &[&resource])?])?;
        property.call("setValue", &[&resource, &resolved_value])?;
    }
    this.assign_item("resources", &[None], resource.clone())?;
    Ok(Value::Null)
}

/// `getPHPFileClosure()`.
fn get_php_file_closure(_: &Value, args: &[Value]) -> Outcome {
    let message = php::concat(&[&"The port cannot run the PHP file ".into(), &args[0]])?;
    Err(php::exception("LogicException", &[&message])?)
}
