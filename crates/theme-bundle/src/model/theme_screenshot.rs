//! `ThemeScreenshot`.
//!
//! Upstream: sylius/theme-bundle/src/Model/ThemeScreenshot.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Model\ThemeScreenshot";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private string $path")
        .property("private ?string $title = null")
        .property("private ?string $description = null")
        .setter("__construct(string $path)", "path")
        .getter("getPath(): string", "path")
        .getter("getTitle(): ?string", "title")
        .setter("setTitle(?string $title): void", "title")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .register();
}
