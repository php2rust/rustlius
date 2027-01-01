//! `PreLoadAssetsEventListener`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/EventListener/PreLoadAssetsEventListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\EventListener\PreLoadAssetsEventListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Symfony\Component\HttpKernel\Event\ResponseEvent",
            r"Symfony\Component\WebLink\Link",
            r"Symfony\WebpackEncoreBundle\Asset\TagRenderer",
        ])
        .property("private $tagRenderer")
        .setter("__construct(TagRenderer $tagRenderer)", "tagRenderer")
        .method(
            "onKernelResponse(ResponseEvent $event): void",
            on_kernel_response,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "private createLink(string $rel, string $href): Link",
            create_link,
        )
        .register();
}

/// `onKernelResponse()`.
fn on_kernel_response(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let mut link;
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let request = event.call("getRequest", &[])?;
    let mut link_provider = request
        .get("attributes")?
        .call("get", &[&Value::from("_links")])?;
    if link_provider.is_null() {
        request.get("attributes")?.call(
            "set",
            &[
                &Value::from("_links"),
                &construct(r"Symfony\Component\WebLink\GenericLinkProvider", &[])?,
            ],
        )?;
    }
    link_provider = request
        .get("attributes")?
        .call("get", &[&Value::from("_links")])?;
    let default_attributes = this.get("tagRenderer")?.call("getDefaultAttributes", &[])?;
    for (_, mut attributes) in this
        .get("tagRenderer")?
        .call("getRenderedScripts", &[&Value::from(true)])?
        .pairs()?
    {
        let src = attributes.item(&Value::from("src"))?;
        attributes = php::array_merge(&[
            &php::to_array(&default_attributes)?,
            &php::to_array(&attributes)?,
        ])?;
        php::unset(&mut attributes, &Value::from("src"))?;
        php::unset(&mut attributes, &Value::from("rel"))?;
        php::unset(&mut attributes, &Value::from("as"))?;
        link = this
            .call("createLink", &[&Value::from("preload"), &src])?
            .call(
                "withAttribute",
                &[&Value::from("as"), &Value::from("script")],
            )?;
        for (k, v) in attributes.pairs()? {
            link = link.call("withAttribute", &[&k, &v])?;
        }
        link_provider = link_provider.call("withLink", &[&link])?;
    }
    for (_, mut attributes) in this
        .get("tagRenderer")?
        .call("getRenderedStyles", &[&Value::from(true)])?
        .pairs()?
    {
        let href = attributes.item(&Value::from("href"))?;
        attributes = php::array_merge(&[
            &php::to_array(&default_attributes)?,
            &php::to_array(&attributes)?,
        ])?;
        php::unset(&mut attributes, &Value::from("href"))?;
        php::unset(&mut attributes, &Value::from("rel"))?;
        php::unset(&mut attributes, &Value::from("as"))?;
        link = this
            .call("createLink", &[&Value::from("preload"), &href])?
            .call(
                "withAttribute",
                &[&Value::from("as"), &Value::from("style")],
            )?;
        for (k, v) in attributes.pairs()? {
            link = link.call("withAttribute", &[&k, &v])?;
        }
        link_provider = link_provider.call("withLink", &[&link])?;
    }
    request
        .get("attributes")?
        .call("set", &[&Value::from("_links"), &link_provider])?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.response" => Value::from(php_array!["onKernelResponse", 50])],
    ))
}

/// `createLink()`.
fn create_link(_: &Value, args: &[Value]) -> Outcome {
    let rel = &args[0];
    let href = &args[1];
    construct(r"Symfony\Component\WebLink\Link", &[rel, href])
}
