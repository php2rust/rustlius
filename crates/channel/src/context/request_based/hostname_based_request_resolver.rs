//! `HostnameBasedRequestResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context/RequestBased/HostnameBasedRequestResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Channel\Context\RequestBased\HostnameBasedRequestResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Channel\Context\RequestBased\RequestResolverInterface"])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private ChannelRepositoryInterface $channelRepository")
        .method(
            "__construct(ChannelRepositoryInterface $channelRepository)",
            constructor,
        )
        .method(
            "findChannel(Request $request): ?ChannelInterface",
            find_channel,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `findChannel()`.
fn find_channel(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let hostname = request.call("getHost", &[])?;
    let mut channel = this
        .get("channelRepository")?
        .call("findOneEnabledByHostname", &[&hostname])?;
    if !channel.is_null()
        || !php::in_array(&[
            &hostname,
            &Value::from(php_array!["localhost", "127.0.0.1", "::1"]),
            &Value::from(true),
        ])?
        .is_truthy()
    {
        return Ok(channel);
    }
    for (_, localhost_equivalent) in
        Value::from(php_array!["localhost", "127.0.0.1", "::1"]).pairs()?
    {
        if same(&localhost_equivalent, &hostname) {
            continue;
        }
        channel = this
            .get("channelRepository")?
            .call("findOneEnabledByHostname", &[&localhost_equivalent])?;
        if !channel.is_null() {
            return Ok(channel);
        }
    }
    Ok(Value::Null)
}
