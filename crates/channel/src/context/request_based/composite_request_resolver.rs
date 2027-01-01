//! `CompositeRequestResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context/RequestBased/CompositeRequestResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Context\RequestBased\CompositeRequestResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Channel\Context\RequestBased\RequestResolverInterface"])
        .import(&[
            r"Laminas\Stdlib\PriorityQueue",
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private PriorityQueue $requestResolvers")
        .method("__construct()", constructor)
        .method(
            "addResolver(RequestResolverInterface $requestResolver, int $priority = 0): void",
            add_resolver,
        )
        .method(
            "findChannel(Request $request): ?ChannelInterface",
            find_channel,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "requestResolvers",
        construct(r"Laminas\Stdlib\PriorityQueue", &[])?,
    )?;
    Ok(Value::Null)
}

/// `addResolver()`.
fn add_resolver(this: &Value, args: &[Value]) -> Outcome {
    let request_resolver = &args[0];
    let priority = &args[1];
    this.get("requestResolvers")?
        .call("insert", &[request_resolver, priority])?;
    Ok(Value::Null)
}

/// `findChannel()`.
fn find_channel(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    for (_, request_resolver) in this.get("requestResolvers")?.pairs()? {
        let channel = request_resolver.call("findChannel", &[request])?;
        if !channel.is_null() {
            return Ok(channel);
        }
    }
    Ok(Value::Null)
}
