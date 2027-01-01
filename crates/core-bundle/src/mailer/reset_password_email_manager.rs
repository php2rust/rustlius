//! `ResetPasswordEmailManager`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Mailer/ResetPasswordEmailManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Mailer\ResetPasswordEmailManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Mailer\ResetPasswordEmailManagerInterface"])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Channel\Model\ChannelInterface",
            r"Sylius\Component\Mailer\Sender\SenderInterface",
            r"Sylius\Component\User\Model\UserInterface",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private SenderInterface $emailSender")
        .property("private RouterInterface $router")
        .property("private ChannelContextInterface $channelContext")
        .property("private bool $unsecuredUrls")
        .method(
            "__construct(\
                 SenderInterface $emailSender, RouterInterface $router, ChannelContextInterface \
                 $channelContext, bool $unsecuredUrls = false)",
            constructor,
        )
        .method(
            "sendAdminResetPasswordEmail(UserInterface $user, string $localCode): void",
            send_admin_reset_password_email,
        )
        .method(
            "sendResetPasswordEmail(\
                 UserInterface $user, ChannelInterface $channel, string $localCode): void",
            send_reset_password_email,
        )
        .method(
            "private generateAdminResetPasswordUrl(UserInterface $user): ?string",
            generate_admin_reset_password_url,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailSender", args[0].clone())?;
    this.set("router", args[1].clone())?;
    this.set("channelContext", args[2].clone())?;
    this.set("unsecuredUrls", args[3].clone())?;
    Ok(Value::Null)
}

/// `sendAdminResetPasswordEmail()`.
fn send_admin_reset_password_email(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let local_code = &args[1];
    this.get("emailSender")?.call("send", &[&Value::from("admin_password_reset"), &Value::from(php_array![user.call("getEmail", &[])?]), &Value::from(php_array!["adminUser" => user.clone(), "localeCode" => local_code.clone(), "resetUrl" => this.call("generateAdminResetPasswordUrl", &[user])?])])?;
    Ok(Value::Null)
}

/// `sendResetPasswordEmail()`.
fn send_reset_password_email(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let channel = &args[1];
    let local_code = &args[2];
    this.get("emailSender")?.call("send", &[&Value::from("password_reset"), &Value::from(php_array![user.call("getEmail", &[])?]), &Value::from(php_array!["user" => user.clone(), "localeCode" => local_code.clone(), "channel" => channel.clone()])])?;
    Ok(Value::Null)
}

/// `generateAdminResetPasswordUrl()`.
fn generate_admin_reset_password_url(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let mut hostname = Value::Null;
    let mut path = Value::Null;
    match php::attempt(|| {
        hostname = this
            .get("channelContext")?
            .call("getChannel", &[])?
            .call("getHostname", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Channel\Context\ChannelNotFoundException"],
            ) =>
        {
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
    if hostname.is_null() {
        return Ok(Value::Null);
    }
    match php::attempt(|| {
        path = this.get("router")?.call(
            "generate",
            &[
                &Value::from("sylius_admin_render_password_reset"),
                &Value::from(
                    php_array!["token" => php::strval(&user.call("getPasswordResetToken", &[])?)?],
                ),
                &Value::from(1),
            ],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Routing\Exception\RouteNotFoundException"],
            ) =>
        {
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
    php::concat(&[
        &if this.get("unsecuredUrls")?.is_truthy() {
            "http://".into()
        } else {
            "https://".into()
        },
        &hostname,
        &path,
    ])
}
