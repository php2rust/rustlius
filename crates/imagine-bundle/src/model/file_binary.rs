//! `FileBinary`.
//!
//! Upstream: liip/imagine-bundle/Model/FileBinary.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Model\FileBinary";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Liip\ImagineBundle\Binary\FileBinaryInterface",
            r"Liip\ImagineBundle\Binary\BinaryInterface",
        ])
        .property("protected $path")
        .property("protected $mimeType")
        .property("protected $format")
        .method("__construct($path, $mimeType, $format = null)", constructor)
        .method("getContent()", get_content)
        .getter("getPath()", "path")
        .getter("getMimeType()", "mimeType")
        .getter("getFormat()", "format")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let mime_type = &args[1];
    let format = &args[2];
    this.set("path", path.clone())?;
    this.set("mimeType", mime_type.clone())?;
    this.set("format", format.clone())?;
    Ok(Value::Null)
}

/// `getContent()`.
fn get_content(this: &Value, _: &[Value]) -> Outcome {
    php::file_get_contents(&[&this.get("path")?])
}
