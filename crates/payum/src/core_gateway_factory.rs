//! `CoreGatewayFactory`.
//!
//! Upstream: payum/core/Payum/Core/CoreGatewayFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\CoreGatewayFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\GatewayFactoryInterface"])
        .import(&[r"Payum\Core\Bridge\Spl\ArrayObject"])
        .property("protected $defaultConfig")
        .setter("__construct(array $defaultConfig = [])", "defaultConfig")
        .method("create(array $config = [])", create)
        .method("createConfig(array $config = [])", create_config)
        .method(
            "protected buildClosures(ArrayObject $config)",
            build_closures,
        )
        .method(
            "protected buildActions(Gateway $gateway, ArrayObject $config)",
            build_actions,
        )
        .method(
            "protected buildApis(Gateway $gateway, ArrayObject $config)",
            build_apis,
        )
        .method(
            "protected buildExtensions(Gateway $gateway, ArrayObject $config)",
            build_extensions,
        )
        .register();
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let mut config = args[0].clone();
    config = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&config],
    )?;
    config.call("defaults", &[&this.call("createConfig", &[])?])?;
    let gateway = construct(r"Payum\Core\Gateway", &[])?;
    this.call("buildClosures", &[&config])?;
    this.call("buildActions", &[&gateway, &config])?;
    this.call("buildApis", &[&gateway, &config])?;
    this.call("buildExtensions", &[&gateway, &config])?;
    Ok(gateway)
}

/// The factory for `httplug.message_factory` and `httplug.stream_factory`. PHP looks for the
/// packages that are installed; a Rust program has only this one, which is Nyholm's.
fn http_factory(_: &[Value]) -> Outcome {
    construct(r"Http\Discovery\Psr17Factory", &[])
}

/// Symfony's client for `httplug.client`, the one that a Rust program has.
fn http_client(_: &[Value]) -> Outcome {
    construct(r"Symfony\Component\HttpClient\HttplugClient", &[])
}

/// `twig.env`.
fn twig_environment(_: &[Value]) -> Outcome {
    let loader = construct(r"Twig\Loader\ChainLoader", &[])?;
    construct(r"Twig\Environment", &[&loader])
}

/// `twig.register_paths`.
fn register_twig_paths(args: &[Value]) -> Outcome {
    let config = &args[0];
    let twig = option(config, "twig.env")?;
    if !twig.is_a(r"Twig\Environment") {
        let message = format!(
            r"The `twig.env config option must contains instance of Twig\Environment but got {}`",
            twig.debug_type()
        );
        return Err(php::exception("LogicException", &[&message.into()])?);
    }
    call_static(
        r"Payum\Core\Bridge\Twig\TwigUtil",
        "registerPaths",
        &[&twig, &option(config, "payum.paths")?],
    )?;
    Ok(Value::Null)
}

fn option(config: &Value, name: &str) -> Outcome {
    config.item(&Value::from(name))
}

/// The options that are functions of the other options: PHP calls them in `buildClosures()`.
fn closures() -> PhpArray {
    php_array![
        "httplug.message_factory" => php::closure(http_factory),
        "httplug.stream_factory" => php::closure(http_factory),
        "httplug.client" => php::closure(http_client),
        "payum.http_client" => php::closure(|args| {
            construct(
                r"Payum\Core\Bridge\Httplug\HttplugClient",
                &[&option(&args[0], "httplug.client")?],
            )
        }),
        "twig.env" => php::closure(twig_environment),
        "twig.register_paths" => php::closure(register_twig_paths),
    ]
}

/// The options of the actions, the extensions and the APIs.
fn members() -> Outcome<PhpArray> {
    Ok(php_array![
        "payum.template.layout" => "@PayumCore/layout.html.twig",
        "payum.action.get_http_request" => construct(r"Payum\Core\Bridge\PlainPhp\Action\GetHttpRequestAction", &[])?,
        "payum.action.capture_payment" => construct(r"Payum\Core\Action\CapturePaymentAction", &[])?,
        "payum.action.authorize_payment" => construct(r"Payum\Core\Action\AuthorizePaymentAction", &[])?,
        "payum.action.payout_payout" => construct(r"Payum\Core\Action\PayoutPayoutAction", &[])?,
        "payum.action.execute_same_request_with_model_details" => construct(r"Payum\Core\Action\ExecuteSameRequestWithModelDetailsAction", &[])?,
        "payum.action.render_template" => php::closure(|args| {
            construct(
                r"Payum\Core\Bridge\Twig\Action\RenderTemplateAction",
                &[&option(&args[0], "twig.env")?, &option(&args[0], "payum.template.layout")?],
            )
        }),
        "payum.extension.endless_cycle_detector" => construct(r"Payum\Core\Extension\EndlessCycleDetectorExtension", &[])?,
        "payum.action.get_currency" => php::closure(|args| {
            construct(
                r"Payum\Core\Action\GetCurrencyAction",
                &[&option(&args[0], "payum.iso4217")?],
            )
        }),
        "payum.prepend_actions" => PhpArray::new(),
        "payum.prepend_extensions" => PhpArray::new(),
        "payum.prepend_apis" => PhpArray::new(),
        "payum.default_options" => PhpArray::new(),
        "payum.required_options" => PhpArray::new(),
        "payum.api.http_client" => php::closure(|args| option(&args[0], "payum.http_client")),
        "payum.security.token_storage" => Value::Null,
    ])
}

/// `createConfig()`.
fn create_config(this: &Value, args: &[Value]) -> Outcome {
    let mut config = args[0].clone();
    config = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&config],
    )?;
    config.call("defaults", &[&this.get("defaultConfig")?])?;
    config.call("defaults", &[&closures().into()])?;
    config.call("defaults", &[&members()?.into()])?;
    if config
        .item(&Value::from("payum.security.token_storage"))?
        .is_truthy()
    {
        {
            let value = php::closure(move |args| {
                let config = &args[0];
                construct(
                    r"Payum\Core\Action\GetTokenAction",
                    &[&config.item(&Value::from("payum.security.token_storage"))?],
                )
            });
            php::assign(&mut config, &[Some("payum.action.get_token".into())], value)?;
        }
    }
    let paths = match config.item(&Value::from("payum.paths"))? {
        paths if paths.is_truthy() => paths,
        _ => Value::from(PhpArray::new()),
    };
    let paths = php::array_replace(&[
        &Value::from(
            php_array!["PayumCore" => package_bundle::files::url("payum/core/Payum/Core/Resources/views")],
        ),
        &paths,
    ])?;
    php::assign(&mut config, &[Some("payum.paths".into())], paths)?;
    php::to_array(&config)
}

/// `buildClosures()`.
fn build_closures(_: &Value, args: &[Value]) -> Outcome {
    let mut config = args[0].clone();
    for (_, name) in Value::from(php_array![
        "httplug.message_factory",
        "httplug.stream_factory",
        "httplug.client",
        "payum.http_client",
        "payum.paths",
        "twig.env",
        "twig.register_paths"
    ])
    .pairs()?
    {
        let value = config.item(&name)?;
        if php::is_callable(&[&value])?.is_truthy() {
            {
                let value = php::call_user_func(&[&value, &config])?;
                php::assign(&mut config, &[Some(name.clone())], value)?;
            }
        }
    }
    for (name, value) in config.pairs()? {
        if php::is_callable(&[&value])?.is_truthy()
            && !(php::is_string(&[&value])?.is_truthy()
                && php::function_exists(&[&php::concat(&[&Value::from(r"\"), &value])?])?
                    .is_truthy())
        {
            {
                let value = php::call_user_func(&[&value, &config])?;
                php::assign(&mut config, &[Some(name.clone())], value)?;
            }
        }
    }
    Ok(Value::Null)
}

/// `buildActions()`.
fn build_actions(_: &Value, args: &[Value]) -> Outcome {
    let gateway = &args[0];
    let config = &args[1];
    for (name, value) in config.pairs()? {
        if same(
            &Value::from(0),
            &php::strpos(&[&name, &Value::from("payum.action")])?,
        ) {
            let prepend =
                php::in_array(&[&name, &config.item(&Value::from("payum.prepend_actions"))?])?;
            gateway.call("addAction", &[&value, &prepend])?;
        }
    }
    Ok(Value::Null)
}

/// `buildApis()`.
fn build_apis(_: &Value, args: &[Value]) -> Outcome {
    let gateway = &args[0];
    let config = &args[1];
    for (name, value) in config.pairs()? {
        if same(
            &Value::from(0),
            &php::strpos(&[&name, &Value::from("payum.api")])?,
        ) {
            let prepend =
                php::in_array(&[&name, &config.item(&Value::from("payum.prepend_apis"))?])?;
            gateway.call("addApi", &[&value, &prepend])?;
        }
    }
    Ok(Value::Null)
}

/// `buildExtensions()`.
fn build_extensions(_: &Value, args: &[Value]) -> Outcome {
    let gateway = &args[0];
    let config = &args[1];
    for (name, value) in config.pairs()? {
        if same(
            &Value::from(0),
            &php::strpos(&[&name, &Value::from("payum.extension")])?,
        ) {
            let prepend = php::in_array(&[
                &name,
                &config.item(&Value::from("payum.prepend_extensions"))?,
            ])?;
            gateway.call("addExtension", &[&value, &prepend])?;
        }
    }
    Ok(Value::Null)
}
