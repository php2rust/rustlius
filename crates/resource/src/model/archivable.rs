//! `ArchivableTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Model/ArchivableTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn archivable(class: Class) -> Class {
    class
        .property("protected $archivedAt")
        .getter(r"getArchivedAt(): ?\DateTimeInterface", "archivedAt")
        .setter(
            r"setArchivedAt(?\DateTimeInterface $archivedAt): void",
            "archivedAt",
        )
}
