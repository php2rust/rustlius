//! `Image`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Image.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Image";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[
            r"Sylius\Component\Core\Model\ImageInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .import(&["SplFileInfo"])
        .property("protected $id")
        .property("protected $type")
        .property("protected $file")
        .property("protected $path")
        .property("protected $owner")
        .getter("getId()", "id")
        .getter("getType(): ?string", "type")
        .setter("setType(?string $type): void", "type")
        .getter("getFile(): ?SplFileInfo", "file")
        .setter("setFile(?SplFileInfo $file): void", "file")
        .method("hasFile(): bool", has_file)
        .getter("getPath(): ?string", "path")
        .setter("setPath(?string $path): void", "path")
        .method("hasPath(): bool", has_path)
        .getter("getOwner()", "owner")
        .setter("setOwner($owner): void", "owner")
        .register();
}

/// `hasFile()`.
fn has_file(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("file")?.is_null()))
}

/// `hasPath()`.
fn has_path(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("path")?.is_null()))
}
