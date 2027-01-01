//! `Binary`.
//!
//! Upstream: liip/imagine-bundle/Model/Binary.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Model\Binary";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Binary\BinaryInterface"])
        .property("protected $content")
        .property("protected $mimeType")
        .property("protected $format")
        .method(
            "__construct($content, $mimeType, $format = null)",
            constructor,
        )
        .getter("getContent()", "content")
        .getter("getMimeType()", "mimeType")
        .getter("getFormat()", "format")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let content = &args[0];
    let mime_type = &args[1];
    let format = &args[2];
    this.set("content", content.clone())?;
    this.set("mimeType", mime_type.clone())?;
    this.set("format", format.clone())?;
    Ok(Value::Null)
}
