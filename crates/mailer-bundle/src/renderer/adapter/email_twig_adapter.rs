//! `EmailTwigAdapter`.
//!
//! Upstream: sylius/mailer-bundle/src/Bundle/Renderer/Adapter/EmailTwigAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MailerBundle\Renderer\Adapter\EmailTwigAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Mailer\Renderer\Adapter\AbstractAdapter")
        .import(&[
            r"Sylius\Component\Mailer\Model\EmailInterface",
            r"Sylius\Component\Mailer\Renderer\RenderedEmail",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Twig\Environment",
        ])
        .property("protected Environment $twig")
        .method(
            "__construct(Environment $twig, ?EventDispatcherInterface $dispatcher = null)",
            constructor,
        )
        .method(
            "render(EmailInterface $email, array $data = []): RenderedEmail",
            render,
        )
        .method(
            "private getRenderedEmail(EmailInterface $email, array $data): RenderedEmail",
            get_rendered_email,
        )
        .method(
            "private provideEmailWithTemplate(EmailInterface $email, array $data): RenderedEmail",
            provide_email_with_template,
        )
        .method(
            "private provideEmailWithoutTemplate(\
                 EmailInterface $email, array $data): RenderedEmail",
            provide_email_without_template,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("twig", args[0].clone())?;
    let dispatcher = &args[1];
    this.set("dispatcher", dispatcher.clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    let data = &args[1];
    let rendered_email = this.call("getRenderedEmail", &[email, data])?;
    let mut event = construct(
        r"Sylius\Component\Mailer\Event\EmailRenderEvent",
        &[&rendered_email],
    )?;
    if !this.get("dispatcher")?.is_null() {
        event = this
            .get("dispatcher")?
            .call("dispatch", &[&event, &Value::from("sylius.email_rendered")])?;
    }
    event.call("getRenderedEmail", &[])
}

/// `getRenderedEmail()`.
fn get_rendered_email(this: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    let data = &args[1];
    if !email.call("getTemplate", &[])?.is_null() {
        return this.call("provideEmailWithTemplate", &[email, data]);
    }
    this.call("provideEmailWithoutTemplate", &[email, data])
}

/// `provideEmailWithTemplate()`.
fn provide_email_with_template(this: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    let mut data = args[1].clone();
    data = this.get("twig")?.call("mergeGlobals", &[&data])?;
    let template = this
        .get("twig")?
        .call("load", &[&php::strval(&email.call("getTemplate", &[])?)?])?
        .call("unwrap", &[&this.get("twig")?])?;
    let subject = php::trim(&[&template.call("renderBlock", &[&Value::from("subject"), &data])?])?;
    let body = template.call("renderBlock", &[&Value::from("body"), &data])?;
    construct(
        r"Sylius\Component\Mailer\Renderer\RenderedEmail",
        &[&subject, &body],
    )
}

/// `provideEmailWithoutTemplate()`.
fn provide_email_without_template(_: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    let data = &args[1];
    let twig = construct(
        r"Twig\Environment",
        &[&construct(
            r"Twig\Loader\ArrayLoader",
            &[&Value::from(PhpArray::new())],
        )?],
    )?;
    let subject_template = twig.call(
        "createTemplate",
        &[&php::strval(&email.call("getSubject", &[])?)?],
    )?;
    let body_template = twig.call(
        "createTemplate",
        &[&php::strval(&email.call("getContent", &[])?)?],
    )?;
    let subject = php::trim(&[&subject_template.call("render", &[data])?])?;
    let body = body_template.call("render", &[data])?;
    construct(
        r"Sylius\Component\Mailer\Renderer\RenderedEmail",
        &[&subject, &body],
    )
}
