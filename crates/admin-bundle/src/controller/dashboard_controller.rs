//! `DashboardController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Controller/DashboardController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Controller\DashboardController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
            r"Twig\Environment",
        ])
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private Environment $templatingEngine")
        .property("private RouterInterface $router")
        .method(
            "__construct(\
                 ChannelRepositoryInterface $channelRepository, Environment $templatingEngine, \
                 RouterInterface $router)",
            constructor,
        )
        .method("__invoke(Request $request): Response", invoke)
        .method(
            "private findChannelByCodeOrFindFirst(?string $channelCode): ?ChannelInterface",
            find_channel_by_code_or_find_first,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("templatingEngine", args[1].clone())?;
    this.set("router", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let channel = this.call(
        "findChannelByCodeOrFindFirst",
        &[&if request
            .get("query")?
            .call("has", &[&Value::from("channel")])?
            .is_truthy()
        {
            php::strval(
                &request
                    .get("query")?
                    .call("get", &[&Value::from("channel")])?,
            )?
        } else {
            Value::Null
        }],
    )?;
    if channel.is_null() {
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("router")?
                .call("generate", &[&Value::from("sylius_admin_channel_create")])?],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&this.get("templatingEngine")?.call(
            "render",
            &[
                &Value::from("@SyliusAdmin/dashboard/index.html.twig"),
                &Value::from(php_array!["channel" => channel.clone()]),
            ],
        )?],
    )
}

/// `findChannelByCodeOrFindFirst()`.
fn find_channel_by_code_or_find_first(this: &Value, args: &[Value]) -> Outcome {
    let channel_code = &args[0];
    if !channel_code.is_null() {
        let channel = this
            .get("channelRepository")?
            .call("findOneByCode", &[channel_code])?;
        assert::null_or_is_instance_of(&[
            &channel,
            &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
        ])?;
        return Ok(channel);
    }
    let channel = match this
        .get("channelRepository")?
        .call(
            "findBy",
            &[
                &Value::from(php_array!["enabled" => true]),
                &Value::from(php_array!["id" => "ASC"]),
                &Value::from(1),
            ],
        )?
        .item(&Value::from(0))?
    {
        Value::Null => match this
            .get("channelRepository")?
            .call(
                "findBy",
                &[
                    &Value::from(PhpArray::new()),
                    &Value::from(php_array!["id" => "ASC"]),
                    &Value::from(1),
                ],
            )?
            .item(&Value::from(0))?
        {
            Value::Null => Value::Null,
            value => value,
        },
        value => value,
    };
    assert::null_or_is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    Ok(channel)
}
