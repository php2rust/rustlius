//! `ChannelNameExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/ChannelNameExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\ChannelNameExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface"])
        .property("private ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(ChannelRepositoryInterface $channelRepository)",
            constructor,
        )
        .method("getFilters(): array", get_filters)
        .method(
            "getChannelNameByCode(string $code): string",
            get_channel_name_by_code,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_channel_name"),
            &Value::from(php_array![this.clone(), "getChannelNameByCode"])
        ]
    )?]))
}

/// `getChannelNameByCode()`.
fn get_channel_name_by_code(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    this.get("channelRepository")?
        .call("findOneByCode", &[code])?
        .call("getName", &[])
}
