//! `ZoneMember`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Model/ZoneMember.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Model\ZoneMember";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Addressing\Model\ZoneMemberInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $code")
        .property("protected $belongsTo")
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getBelongsTo(): ?ZoneInterface", "belongsTo")
        .setter("setBelongsTo(?ZoneInterface $belongsTo): void", "belongsTo")
        .register();
}
