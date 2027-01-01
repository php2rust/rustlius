//! `ChannelContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context/RequestBased/ChannelContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Context\RequestBased\ChannelContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Channel\Context\ChannelContextInterface"])
        .import(&[
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private RequestResolverInterface $requestResolver")
        .property("private RequestStack $requestStack")
        .method(
            "__construct(RequestResolverInterface $requestResolver, RequestStack $requestStack)",
            constructor,
        )
        .method("getChannel(): ChannelInterface", get_channel)
        .method(
            "private getChannelForRequest(Request $request): ChannelInterface",
            get_channel_for_request,
        )
        .method("private getMainRequest(): Request", get_main_request)
        .method(
            "private assertChannelWasFound(?ChannelInterface $channel): void",
            assert_channel_was_found,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestResolver", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
    Ok(Value::Null)
}

/// `getChannel()`.
fn get_channel(this: &Value, _: &[Value]) -> Outcome {
    match php::attempt(|| {
        this.call(
            "getChannelForRequest",
            &[&this.call("getMainRequest", &[])?],
        )
    }) {
        Ok(value) => Ok(value),
        Err(thrown) if php::is_thrown(&thrown, &["UnexpectedValueException"]) => {
            let exception = php::caught(thrown);
            Err(php::exception(
                r"Sylius\Component\Channel\Context\ChannelNotFoundException",
                &[&Value::Null, &exception],
            )?)
        }
        Err(thrown) => Err(thrown),
    }
}

/// `getChannelForRequest()`.
fn get_channel_for_request(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let channel = this
        .get("requestResolver")?
        .call("findChannel", &[request])?;
    this.call("assertChannelWasFound", &[&channel])?;
    Ok(channel)
}

/// `getMainRequest()`.
fn get_main_request(this: &Value, _: &[Value]) -> Outcome {
    let main_request = this.get("requestStack")?.call("getMainRequest", &[])?;
    if main_request.is_null() {
        return Err(php::exception(
            "UnexpectedValueException",
            &[&Value::from("There are not any requests on request stack")],
        )?);
    }
    Ok(main_request)
}

/// `assertChannelWasFound()`.
fn assert_channel_was_found(_: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    if channel.is_null() {
        return Err(php::exception(
            "UnexpectedValueException",
            &[&Value::from("Channel was not found for given request")],
        )?);
    }
    Ok(Value::Null)
}
