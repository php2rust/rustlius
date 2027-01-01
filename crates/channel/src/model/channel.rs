//! `Channel`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Model/Channel.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Model\Channel";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            "Stringable",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\ToggleableInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .uses(resource::model::toggleable::toggleable)
        .property("protected $id")
        .property("protected $code")
        .property("protected $name")
        .property("protected $description")
        .property("protected $hostname")
        .property("protected $color")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .getter("getName(): ?string", "name")
        .setter("setName(?string $name): void", "name")
        .getter("getDescription(): ?string", "description")
        .setter("setDescription(?string $description): void", "description")
        .getter("getHostname(): ?string", "hostname")
        .setter("setHostname(?string $hostname): void", "hostname")
        .getter("getColor(): ?string", "color")
        .setter("setColor(?string $color): void", "color")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.get("name")?)
}
