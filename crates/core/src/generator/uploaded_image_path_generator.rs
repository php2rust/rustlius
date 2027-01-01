//! `UploadedImagePathGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Generator/UploadedImagePathGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Generator\UploadedImagePathGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Generator\ImagePathGeneratorInterface"])
        .import(&[r"Sylius\Component\Core\Model\ImageInterface"])
        .method("generate(ImageInterface $image): string", generate)
        .method("private expandPath(string $path): string", expand_path)
        .register();
}

/// `generate()`.
fn generate(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    let file = image.call("getFile", &[])?;
    let hash = php::bin2hex(&[&php::random_bytes(&[&Value::from(16)])?])?;
    this.call(
        "expandPath",
        &[&php::concat(&[
            &hash,
            &Value::from("."),
            &file.call("guessExtension", &[])?,
        ])?],
    )
}

/// `expandPath()`.
fn expand_path(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    php::sprintf(&[
        &Value::from("%s/%s/%s"),
        &php::substr(&[path, &Value::from(0), &Value::from(2)])?,
        &php::substr(&[path, &Value::from(2), &Value::from(2)])?,
        &php::substr(&[path, &Value::from(4)])?,
    ])
}
