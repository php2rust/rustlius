//! `WhitespacePathNormalizer`.
//!
//! Upstream: league/flysystem/src/WhitespacePathNormalizer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\WhitespacePathNormalizer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"League\Flysystem\PathNormalizer"])
        .property("private bool $allowRelativePaths")
        .setter(
            "__construct(bool $allowRelativePathTraversal = true)",
            "allowRelativePaths",
        )
        .method("normalizePath(string $path): string", normalize_path)
        .register();
}

/// `normalizePath()`.
fn normalize_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let unix_path = php::str_replace(&[&Value::from(r"\"), &Value::from("/"), path])?;
    let match_ = php::preg_match(&[&Value::from(r"#\p{C}+#u"), &unix_path])?;
    if !same(&match_, &Value::from(0)) {
        return Err(php::to_thrown(&call_static(
            r"League\Flysystem\CorruptedPathDetected",
            "forPath",
            &[path],
        )?));
    }
    let mut parts = Value::from(PhpArray::new());
    for (_, part) in php::explode(&[&Value::from("/"), &unix_path])?.pairs()? {
        {
            let subject = part.clone();
            if loose(&subject, &Value::from("")) || loose(&subject, &Value::from(".")) {
            } else if loose(&subject, &Value::from("..")) {
                if same(&this.get("allowRelativePaths")?, &Value::from(false)) || !parts.is_truthy()
                {
                    return Err(php::to_thrown(&call_static(
                        r"League\Flysystem\PathTraversalDetected",
                        "forPath",
                        &[path],
                    )?));
                }
                php::array_pop(&mut parts, &[])?;
            } else {
                php::assign(&mut parts, &[None], part.clone())?;
            }
        }
    }
    php::implode(&[&Value::from("/"), &parts])
}
