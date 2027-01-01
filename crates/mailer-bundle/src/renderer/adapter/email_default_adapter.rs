//! `EmailDefaultAdapter`.
//!
//! Upstream: sylius/mailer-bundle/src/Bundle/Renderer/Adapter/EmailDefaultAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\MailerBundle\Renderer\Adapter\EmailDefaultAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Mailer\Renderer\Adapter\AbstractAdapter")
        .import(&[
            r"Sylius\Component\Mailer\Model\EmailInterface",
            r"Sylius\Component\Mailer\Renderer\RenderedEmail",
        ])
        .method(
            "render(EmailInterface $email, array $data = []): RenderedEmail",
            render,
        )
        .register();
}

/// `render()`.
fn render(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        "RuntimeException",
        &[&php::sprintf(&[
            &Value::from(
                "You need to configure an adapter to render the email. Take a look at %s \
                 (requires \"symfony/twig-bundle\" library).",
            ),
            &Value::from(r"Sylius\Bundle\MailerBundle\Renderer\Adapter\EmailTwigAdapter"),
        ])?],
    )?)
}
