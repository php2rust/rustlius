//! `ChannelUrlExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig/ChannelUrlExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Twig\ChannelUrlExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpFoundation\UrlHelper",
        ])
        .property("private ChannelContextInterface $channelContext")
        .property("private UrlHelper $urlHelper")
        .property("private bool $unsecuredUrls")
        .property("private ?RequestStack $requestStack")
        .method(
            "__construct(\
                 ChannelContextInterface $channelContext, UrlHelper $urlHelper, bool \
                 $unsecuredUrls = false, ?RequestStack $requestStack = null)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .method(
            "generateChannelUrl(string $path, ?ChannelInterface $channel = null): string",
            generate_channel_url,
        )
        .method(
            "private isRequestHostTrusted(): bool",
            is_request_host_trusted,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let channel_context = &args[0];
    let url_helper = &args[1];
    let unsecured_urls = &args[2];
    let request_stack = &args[3];
    this.set("channelContext", channel_context.clone())?;
    this.set("urlHelper", url_helper.clone())?;
    this.set("unsecuredUrls", unsecured_urls.clone())?;
    this.set("requestStack", request_stack.clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_channel_url"),
            &Value::from(php_array![this.clone(), "generateChannelUrl"])
        ]
    )?]))
}

/// `generateChannelUrl()`.
fn generate_channel_url(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let mut channel = args[1].clone();
    if channel.is_null() {
        channel = this.get("channelContext")?.call("getChannel", &[])?;
    }
    if !channel.call("getHostname", &[])?.is_null() {
        return php::concat(&[
            &if this.get("unsecuredUrls")?.is_truthy() {
                "http://".into()
            } else {
                "https://".into()
            },
            &channel.call("getHostname", &[])?,
            path,
        ]);
    }
    if !this.call("isRequestHostTrusted", &[])?.is_truthy() {
        return Ok(path.clone());
    }
    this.get("urlHelper")?.call("getAbsoluteUrl", &[path])
}

/// `isRequestHostTrusted()`.
fn is_request_host_trusted(this: &Value, _: &[Value]) -> Outcome {
    if this.get("requestStack")?.is_null()
        || this
            .get("requestStack")?
            .call("getMainRequest", &[])?
            .is_null()
    {
        return Ok(Value::from(false));
    }
    Ok(Value::from(!same(
        &Value::from(PhpArray::new()),
        &call_static(
            r"Symfony\Component\HttpFoundation\Request",
            "getTrustedHosts",
            &[],
        )?,
    )))
}
