//! `CachedPerRequestChannelContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context/CachedPerRequestChannelContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Context\CachedPerRequestChannelContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Channel\Context\ChannelContextInterface"])
        .import(&[
            "SplObjectStorage",
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private SplObjectStorage $requestToChannelMap")
        .property("private SplObjectStorage $requestToExceptionMap")
        .property("private ChannelContextInterface $decoratedChannelContext")
        .property("private RequestStack $requestStack")
        .method(
            "__construct(\
                 ChannelContextInterface $decoratedChannelContext, RequestStack $requestStack)",
            constructor,
        )
        .method("getChannel(): ChannelInterface", get_channel)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedChannelContext", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
    this.set("requestToChannelMap", construct("SplObjectStorage", &[])?)?;
    this.set("requestToExceptionMap", construct("SplObjectStorage", &[])?)?;
    Ok(Value::Null)
}

/// `getChannel()`.
fn get_channel(this: &Value, _: &[Value]) -> Outcome {
    let object_identifier = this.get("requestStack")?.call("getMainRequest", &[])?;
    if object_identifier.is_null() {
        return this.get("decoratedChannelContext")?.call("getChannel", &[]);
    }
    if this
        .get("requestToExceptionMap")?
        .has_item(&object_identifier)?
    {
        return Err(php::to_thrown(
            &this
                .get("requestToExceptionMap")?
                .item(&object_identifier)?,
        ));
    }
    match php::attempt(|| {
        if !this
            .get("requestToChannelMap")?
            .has_item(&object_identifier)?
        {
            this.assign_item(
                "requestToChannelMap",
                &[Some(object_identifier.clone())],
                this.get("decoratedChannelContext")?
                    .call("getChannel", &[])?,
            )?;
        }
        this.get("requestToChannelMap")?.item(&object_identifier)
    }) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Channel\Context\ChannelNotFoundException"],
            ) =>
        {
            let exception = php::caught(thrown);
            this.assign_item(
                "requestToExceptionMap",
                &[Some(object_identifier)],
                exception.clone(),
            )?;
            Err(php::to_thrown(&exception))
        }
        Err(thrown) => Err(thrown),
    }
}
