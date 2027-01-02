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

/// `createConfig()`.
fn create_config(this: &Value, args: &[Value]) -> Outcome {
    let mut config = args[0].clone();
    config = call_static(
        r"Payum\Core\Bridge\Spl\ArrayObject",
        "ensureArrayObject",
        &[&config],
    )?;
    config.call("defaults", &[&this.get("defaultConfig")?])?;
    config.call("defaults", &[&Value::from(php_array!["httplug.message_factory" => php::closure(move |_| { if php::class_exists(&[&Value::from(r"Http\Discovery\MessageFactoryDiscovery")])?.is_truthy() {
return call_static(r"Http\Discovery\MessageFactoryDiscovery", "find", &[]);
}
if php::class_exists(&[&Value::from(r"GuzzleHttp\Psr7\Request")])?.is_truthy() {
return construct(r"Http\Message\MessageFactory\GuzzleMessageFactory", &[]);
}
if php::class_exists(&[&Value::from(r"Laminas\Diactoros\Request")])?.is_truthy() || php::class_exists(&[&Value::from(r"Zend\Diactoros\Request")])?.is_truthy() {
return construct(r"Http\Message\MessageFactory\DiactorosMessageFactory", &[]);
}
if php::class_exists(&[&Value::from(r"Nyholm\Psr7\Request")])?.is_truthy() {
return construct(r"Nyholm\Psr7\Factory\HttplugFactory", &[]);
}
Err(php::exception("LogicException", &[&Value::from("The httplug.message_factory could not be guessed. Install one of the \
                 following packages: php-http/guzzle6-adapter, zendframework/zend-diactoros. \
                 You can also overwrite the config option with your implementation.")])?)
 }), "httplug.stream_factory" => php::closure(move |_| { if php::class_exists(&[&Value::from(r"Http\Discovery\StreamFactoryDiscovery")])?.is_truthy() {
return call_static(r"Http\Discovery\StreamFactoryDiscovery", "find", &[]);
}
if php::class_exists(&[&Value::from(r"GuzzleHttp\Psr7\Request")])?.is_truthy() {
return construct(r"Http\Message\StreamFactory\GuzzleStreamFactory", &[]);
}
if php::class_exists(&[&Value::from(r"Zend\Diactoros\Request")])?.is_truthy() {
return construct(r"Http\Message\StreamFactory\DiactorosStreamFactory", &[]);
}
if php::class_exists(&[&Value::from(r"Nyholm\Psr7\Request")])?.is_truthy() {
return construct(r"Nyholm\Psr7\Factory\HttplugFactory", &[]);
}
Err(php::exception("LogicException", &[&Value::from("The httplug.stream_factory could not be guessed. Install one of the following \
                 packages: php-http/guzzle6-adapter, zendframework/zend-diactoros. You can also \
                 overwrite the config option with your implementation.")])?)
 }), "httplug.client" => php::closure(move |args| { let config = &args[0];
if php::class_exists(&[&Value::from(r"Http\Discovery\HttpClientDiscovery")])?.is_truthy() {
return call_static(r"Http\Discovery\HttpClientDiscovery", "find", &[]);
}
if php::class_exists(&[&Value::from(r"Http\Adapter\Guzzle7\Client")])?.is_truthy() {
return construct(r"Http\Adapter\Guzzle7\Client", &[]);
}
if php::class_exists(&[&Value::from(r"Http\Adapter\Guzzle6\Client")])?.is_truthy() {
return construct(r"Http\Adapter\Guzzle6\Client", &[]);
}
if php::class_exists(&[&Value::from(r"Http\Adapter\Guzzle5\Client")])?.is_truthy() {
return construct(r"Http\Adapter\Guzzle5\Client", &[]);
}
if php::class_exists(&[&Value::from(r"Symfony\Component\HttpClient\HttplugClient")])?.is_truthy() {
return construct(r"Symfony\Component\HttpClient\HttplugClient", &[]);
}
if php::class_exists(&[&Value::from(r"Http\Client\Socket\Client")])?.is_truthy() {
return construct(r"Http\Client\Socket\Client", &[]);
}
if php::class_exists(&[&Value::from(r"Http\Client\Curl\Client")])?.is_truthy() {
return construct(r"Http\Client\Curl\Client", &[&config.item(&Value::from("httplug.message_factory"))?, &config.item(&Value::from("httplug.stream_factory"))?]);
}
if php::class_exists(&[&Value::from(r"Http\Adapter\Buzz\Client")])?.is_truthy() {
return construct(r"Http\Adapter\Buzz\Client", &[]);
}
Err(php::exception("LogicException", &[&Value::from("The httplug.client could not be guessed. Install one of the following \
                 packages: php-http/guzzle7-adapter, php-http/guzzle6-adapter. You can also \
                 overwrite the config option with your implementation.")])?)
 }), "payum.http_client" => php::closure(move |args| { let config = &args[0];
construct(r"Payum\Core\Bridge\Httplug\HttplugClient", &[&config.item(&Value::from("httplug.client"))?])
 }), "payum.template.layout" => "@PayumCore/layout.html.twig", "twig.env" => php::closure(move |_| { construct(r"Twig\Environment", &[&construct(r"Twig\Loader\ChainLoader", &[])?])
 }), "twig.register_paths" => php::closure(move |args| { let config = &args[0];
let twig = config.item(&Value::from("twig.env"))?;
if loose(&Value::from(false), &Value::from(twig.is_a(r"Twig\Environment"))) {
return Err(php::exception("LogicException", &[&php::sprintf(&[&Value::from(r"The `twig.env config option must contains instance of Twig\Environment but got %s`"), &if php::is_object(&[&twig])?.is_truthy() { php::get_class(&[&twig])? } else { php::gettype(&[&twig])? }])?])?);
}
call_static(r"Payum\Core\Bridge\Twig\TwigUtil", "registerPaths", &[&twig, &config.item(&Value::from("payum.paths"))?])?;
Ok(Value::Null)
 }), "payum.action.get_http_request" => construct(r"Payum\Core\Bridge\PlainPhp\Action\GetHttpRequestAction", &[])?, "payum.action.capture_payment" => construct(r"Payum\Core\Action\CapturePaymentAction", &[])?, "payum.action.authorize_payment" => construct(r"Payum\Core\Action\AuthorizePaymentAction", &[])?, "payum.action.payout_payout" => construct(r"Payum\Core\Action\PayoutPayoutAction", &[])?, "payum.action.execute_same_request_with_model_details" => construct(r"Payum\Core\Action\ExecuteSameRequestWithModelDetailsAction", &[])?, "payum.action.render_template" => php::closure(move |args| { let config = &args[0];
construct(r"Payum\Core\Bridge\Twig\Action\RenderTemplateAction", &[&config.item(&Value::from("twig.env"))?, &config.item(&Value::from("payum.template.layout"))?])
 }), "payum.extension.endless_cycle_detector" => construct(r"Payum\Core\Extension\EndlessCycleDetectorExtension", &[])?, "payum.action.get_currency" => php::closure(move |args| { let config = &args[0];
construct(r"Payum\Core\Action\GetCurrencyAction", &[&config.item(&Value::from("payum.iso4217"))?])
 }), "payum.prepend_actions" => Value::from(PhpArray::new()), "payum.prepend_extensions" => Value::from(PhpArray::new()), "payum.prepend_apis" => Value::from(PhpArray::new()), "payum.default_options" => Value::from(PhpArray::new()), "payum.required_options" => Value::from(PhpArray::new()), "payum.api.http_client" => php::closure(move |args| { let config = &args[0];
config.item(&Value::from("payum.http_client"))
 }), "payum.security.token_storage" => Value::Null])])?;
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
