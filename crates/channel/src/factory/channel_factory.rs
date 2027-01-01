//! `ChannelFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Factory/ChannelFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Factory\ChannelFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Channel\Factory\ChannelFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $defaultFactory")
        .method("__construct(FactoryInterface $defaultFactory)", constructor)
        .method("createNew(): ChannelInterface", create_new)
        .method("createNamed(string $name): ChannelInterface", create_named)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("defaultFactory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("defaultFactory")?.call("createNew", &[])
}

/// `createNamed()`.
fn create_named(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let channel = this.get("defaultFactory")?.call("createNew", &[])?;
    channel.call("setName", &[name])?;
    Ok(channel)
}
