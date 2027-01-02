//! `PayumBuilder`.
//!
//! Upstream: payum/core/Payum/Core/PayumBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\PayumBuilder";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Payum\Core\Registry\RegistryInterface",
            r"Payum\Core\Registry\StorageRegistryInterface",
            r"Payum\Core\Security\TokenFactoryInterface",
            r"Payum\Core\Storage\StorageInterface",
        ])
        .property("protected $httpRequestVerifier")
        .property("protected $tokenFactory")
        .property("protected $genericTokenFactory")
        .property("protected $genericTokenFactoryPaths = []")
        .property("protected $tokenStorage")
        .property("protected $coreGatewayFactory")
        .property("protected $coreGatewayFactoryConfig = []")
        .property("protected $gatewayConfigStorage")
        .property("protected $gateways = []")
        .property("protected $gatewayConfigs = []")
        .property("protected $gatewayFactories = []")
        .property("protected $gatewayFactoryConfigs = []")
        .property("protected $storages = []")
        .property("protected $mainRegistry")
        .property("protected $httpClient")
        .method("addDefaultStorages()", add_default_storages)
        .method(
            "addStorage($modelClass, StorageInterface $storage)",
            add_storage,
        )
        .method("addGateway($name, $gateway)", add_gateway)
        .method(
            "addGatewayFactory($name, $gatewayFactory)",
            add_gateway_factory,
        )
        .method(
            "addGatewayFactoryConfig($name, array $config)",
            add_gateway_factory_config,
        )
        .method(
            "setHttpRequestVerifier($httpRequestVerifier = null)",
            set_http_request_verifier,
        )
        .method("setTokenFactory($tokenFactory = null)", set_token_factory)
        .method(
            "setGenericTokenFactory($tokenFactory = null)",
            set_generic_token_factory,
        )
        .method(
            "setGenericTokenFactoryPaths(array $paths = [])",
            set_generic_token_factory_paths,
        )
        .method(
            "setTokenStorage(?StorageInterface $tokenStorage = null)",
            set_token_storage,
        )
        .method(
            "setCoreGatewayFactory($coreGatewayFactory = null)",
            set_core_gateway_factory,
        )
        .method(
            "setCoreGatewayFactoryConfig(?array $config = null)",
            set_core_gateway_factory_config,
        )
        .method(
            "addCoreGatewayFactoryConfig(array $config)",
            add_core_gateway_factory_config,
        )
        .method(
            "setGatewayConfigStorage(?StorageInterface $gatewayConfigStorage = null)",
            set_gateway_config_storage,
        )
        .method(
            "setMainRegistry(?RegistryInterface $mainRegistry = null)",
            set_main_registry,
        )
        .method(
            "setHttpClient(?HttpClientInterface $httpClient = null)",
            set_http_client,
        )
        .method("getPayum()", get_payum)
        .method(
            "protected buildTokenFactory(\
                 StorageInterface $tokenStorage, StorageRegistryInterface $storageRegistry)",
            build_token_factory,
        )
        .method(
            "protected buildGenericTokenFactory(\
                 TokenFactoryInterface $tokenFactory, array $paths)",
            build_generic_token_factory,
        )
        .method(
            "private buildHttpRequestVerifier(StorageInterface $tokenStorage)",
            build_http_request_verifier,
        )
        .method(
            "private buildCoreGatewayFactory(array $config)",
            build_core_gateway_factory,
        )
        .method(
            "protected buildRegistry(\
                 array $gateways = [], array $storages = [], array $gatewayFactories = [])",
            build_registry,
        )
        .method(
            "protected buildGatewayFactories(GatewayFactoryInterface $coreGatewayFactory)",
            build_gateway_factories,
        )
        .method(
            "protected buildAddedGatewayFactories(GatewayFactoryInterface $coreGatewayFactory)",
            build_added_gateway_factories,
        )
        .method(
            "protected buildOmnipayGatewayFactories(GatewayFactoryInterface $coreGatewayFactory)",
            build_omnipay_gateway_factories,
        )
        .method(
            "protected buildOmnipayV3GatewayFactories(\
                 GatewayFactoryInterface $coreGatewayFactory)",
            build_omnipay_v3_gateway_factories,
        )
        .register();
}

/// `addDefaultStorages()`.
fn add_default_storages(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "setTokenStorage",
        &[&construct(
            r"Payum\Core\Storage\FilesystemStorage",
            &[
                &php::sys_get_temp_dir(&[])?,
                &Value::from(r"Payum\Core\Model\Token"),
                &Value::from("hash"),
            ],
        )?],
    )?
    .call(
        "addStorage",
        &[
            &Value::from(r"Payum\Core\Model\Payment"),
            &construct(
                r"Payum\Core\Storage\FilesystemStorage",
                &[
                    &php::sys_get_temp_dir(&[])?,
                    &Value::from(r"Payum\Core\Model\Payment"),
                    &Value::from("number"),
                ],
            )?,
        ],
    )?
    .call(
        "addStorage",
        &[
            &Value::from(r"Payum\Core\Model\ArrayObject"),
            &construct(
                r"Payum\Core\Storage\FilesystemStorage",
                &[
                    &php::sys_get_temp_dir(&[])?,
                    &Value::from(r"Payum\Core\Model\ArrayObject"),
                ],
            )?,
        ],
    )?
    .call(
        "addStorage",
        &[
            &Value::from(r"Payum\Core\Model\Payout"),
            &construct(
                r"Payum\Core\Storage\FilesystemStorage",
                &[
                    &php::sys_get_temp_dir(&[])?,
                    &Value::from(r"Payum\Core\Model\Payout"),
                ],
            )?,
        ],
    )?;
    Ok(this.clone())
}

/// `addStorage()`.
fn add_storage(this: &Value, args: &[Value]) -> Outcome {
    let model_class = &args[0];
    let storage = &args[1];
    this.assign_item("storages", &[Some(model_class.clone())], storage.clone())?;
    Ok(this.clone())
}

/// `addGateway()`.
fn add_gateway(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let gateway = &args[1];
    if gateway.is_a(r"Payum\Core\GatewayInterface") {
        this.assign_item("gateways", &[Some(name.clone())], gateway.clone())?;
    } else if php::is_array(&[gateway])?.is_truthy() {
        let mut current_config = match this.get("gatewayConfigs")?.item(name)? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        };
        current_config = php::array_replace_recursive(&[&current_config, gateway])?;
        if !current_config.item(&Value::from("factory"))?.is_truthy() {
            return Err(php::exception(
                r"Payum\Core\Exception\InvalidArgumentException",
                &[&Value::from(
                    "Gateway config must have factory set in it and it must not be empty.",
                )],
            )?);
        }
        this.assign_item(
            "gatewayConfigs",
            &[Some(name.clone())],
            current_config.clone(),
        )?;
    } else {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "Gateway argument must be either instance of GatewayInterface or a config \
                 array",
            )],
        )?);
    }
    Ok(this.clone())
}

/// `addGatewayFactory()`.
fn add_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let gateway_factory = &args[1];
    if gateway_factory.is_a(r"Payum\Core\GatewayFactoryInterface")
        || php::is_callable(&[gateway_factory])?.is_truthy()
    {
        this.assign_item(
            "gatewayFactories",
            &[Some(name.clone())],
            gateway_factory.clone(),
        )?;
        return Ok(this.clone());
    }
    Err(php::exception(
        r"Payum\Core\Exception\InvalidArgumentException",
        &[&Value::from("Invalid argument")],
    )?)
}

/// `addGatewayFactoryConfig()`.
fn add_gateway_factory_config(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let config = &args[1];
    let current_config = match this.get("gatewayFactoryConfigs")?.item(name)? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    this.assign_item(
        "gatewayFactoryConfigs",
        &[Some(name.clone())],
        php::array_replace_recursive(&[&current_config, config])?,
    )?;
    Ok(this.clone())
}

/// `setHttpRequestVerifier()`.
fn set_http_request_verifier(this: &Value, args: &[Value]) -> Outcome {
    let http_request_verifier = &args[0];
    if http_request_verifier.is_null()
        || http_request_verifier.is_a(r"Payum\Core\Security\HttpRequestVerifierInterface")
        || php::is_callable(&[http_request_verifier])?.is_truthy()
    {
        this.set("httpRequestVerifier", http_request_verifier.clone())?;
        return Ok(this.clone());
    }
    Err(php::exception(
        r"Payum\Core\Exception\InvalidArgumentException",
        &[&Value::from("Invalid argument")],
    )?)
}

/// `setTokenFactory()`.
fn set_token_factory(this: &Value, args: &[Value]) -> Outcome {
    let token_factory = &args[0];
    if token_factory.is_null()
        || token_factory.is_a(r"Payum\Core\Security\TokenFactoryInterface")
        || php::is_callable(&[token_factory])?.is_truthy()
    {
        this.set("tokenFactory", token_factory.clone())?;
        return Ok(this.clone());
    }
    Err(php::exception(
        r"Payum\Core\Exception\InvalidArgumentException",
        &[&Value::from("Invalid argument")],
    )?)
}

/// `setGenericTokenFactory()`.
fn set_generic_token_factory(this: &Value, args: &[Value]) -> Outcome {
    let token_factory = &args[0];
    if token_factory.is_null()
        || token_factory.is_a(r"Payum\Core\Security\GenericTokenFactoryInterface")
        || php::is_callable(&[token_factory])?.is_truthy()
    {
        this.set("genericTokenFactory", token_factory.clone())?;
        return Ok(this.clone());
    }
    Err(php::exception(
        r"Payum\Core\Exception\InvalidArgumentException",
        &[&Value::from("Invalid argument")],
    )?)
}

/// `setGenericTokenFactoryPaths()`.
fn set_generic_token_factory_paths(this: &Value, args: &[Value]) -> Outcome {
    let paths = &args[0];
    this.set("genericTokenFactoryPaths", paths.clone())?;
    Ok(this.clone())
}

/// `setTokenStorage()`.
fn set_token_storage(this: &Value, args: &[Value]) -> Outcome {
    let token_storage = &args[0];
    this.set("tokenStorage", token_storage.clone())?;
    Ok(this.clone())
}

/// `setCoreGatewayFactory()`.
fn set_core_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let core_gateway_factory = &args[0];
    if core_gateway_factory.is_null()
        || core_gateway_factory.is_a(r"Payum\Core\GatewayFactoryInterface")
        || php::is_callable(&[core_gateway_factory])?.is_truthy()
    {
        this.set("coreGatewayFactory", core_gateway_factory.clone())?;
        return Ok(this.clone());
    }
    Err(php::exception(
        r"Payum\Core\Exception\InvalidArgumentException",
        &[&Value::from("Invalid argument")],
    )?)
}

/// `setCoreGatewayFactoryConfig()`.
fn set_core_gateway_factory_config(this: &Value, args: &[Value]) -> Outcome {
    let config = &args[0];
    this.set("coreGatewayFactoryConfig", config.clone())?;
    Ok(this.clone())
}

/// `addCoreGatewayFactoryConfig()`.
fn add_core_gateway_factory_config(this: &Value, args: &[Value]) -> Outcome {
    let config = &args[0];
    let current_config = match this.get("coreGatewayFactoryConfig")? {
        value if value.is_truthy() => value,
        _ => Value::from(PhpArray::new()),
    };
    this.set(
        "coreGatewayFactoryConfig",
        php::array_replace_recursive(&[&current_config, config])?,
    )?;
    Ok(this.clone())
}

/// `setGatewayConfigStorage()`.
fn set_gateway_config_storage(this: &Value, args: &[Value]) -> Outcome {
    let gateway_config_storage = &args[0];
    this.set("gatewayConfigStorage", gateway_config_storage.clone())?;
    Ok(this.clone())
}

/// `setMainRegistry()`.
fn set_main_registry(this: &Value, args: &[Value]) -> Outcome {
    let main_registry = &args[0];
    this.set("mainRegistry", main_registry.clone())?;
    Ok(this.clone())
}

/// `setHttpClient()`.
fn set_http_client(this: &Value, args: &[Value]) -> Outcome {
    let http_client = &args[0];
    this.set("httpClient", http_client.clone())?;
    Ok(this.clone())
}

/// `getPayum()`.
fn get_payum(this: &Value, _: &[Value]) -> Outcome {
    let token_storage = this.get("tokenStorage")?;
    if loose(&Value::from(false), &token_storage) {
        return Err(php::exception(
            "LogicException",
            &[&Value::from("Token storage must be configured.")],
        )?);
    }
    let storages = this.get("storages")?;
    let token_factory = this.call(
        "buildTokenFactory",
        &[
            &this.get("tokenStorage")?,
            &this.call("buildRegistry", &[&Value::from(PhpArray::new()), &storages])?,
        ],
    )?;
    let generic_token_factory = this.call("buildGenericTokenFactory", &[&token_factory, &php::array_replace(&[&Value::from(php_array!["capture" => "capture.php", "notify" => "notify.php", "authorize" => "authorize.php", "refund" => "refund.php", "payout" => "payout.php"]), &this.get("genericTokenFactoryPaths")?])?])?;
    let http_request_verifier =
        this.call("buildHttpRequestVerifier", &[&this.get("tokenStorage")?])?;
    let core_gateway_factory = this.call("buildCoreGatewayFactory", &[&php::array_replace_recursive(&[&Value::from(php_array!["payum.extension.token_factory" => construct(r"Payum\Core\Extension\GenericTokenFactoryExtension", &[&generic_token_factory])?, "payum.security.token_storage" => token_storage.clone()]), &this.get("coreGatewayFactoryConfig")?])?])?;
    let mut gateway_factories = php::array_replace(&[
        &this.call("buildGatewayFactories", &[&core_gateway_factory])?,
        &this.call("buildOmnipayGatewayFactories", &[&core_gateway_factory])?,
        &this.call("buildOmnipayV3GatewayFactories", &[&core_gateway_factory])?,
        &this.call("buildAddedGatewayFactories", &[&core_gateway_factory])?,
    ])?;
    php::assign(
        &mut gateway_factories,
        &[Some("core".into())],
        core_gateway_factory.clone(),
    )?;
    let mut registry = this.call(
        "buildRegistry",
        &[&this.get("gateways")?, &storages, &gateway_factories],
    )?;
    if this.get("gatewayConfigs")?.is_truthy() {
        let mut gateways = this.get("gateways")?;
        for (name, mut gateway_config) in this.get("gatewayConfigs")?.pairs()? {
            let gateway_factory = registry.call(
                "getGatewayFactory",
                &[&gateway_config.item(&Value::from("factory"))?],
            )?;
            php::unset(&mut gateway_config, &Value::from("factory"))?;
            php::assign(
                &mut gateways,
                &[Some(name.clone())],
                gateway_factory.call("create", &[&gateway_config])?,
            )?;
        }
        registry = this.call("buildRegistry", &[&gateways, &storages, &gateway_factories])?;
    }
    construct(
        r"Payum\Core\Payum",
        &[
            &registry,
            &http_request_verifier,
            &generic_token_factory,
            &token_storage,
        ],
    )
}

/// `buildTokenFactory()`.
fn build_token_factory(this: &Value, args: &[Value]) -> Outcome {
    let token_storage = &args[0];
    let storage_registry = &args[1];
    let mut token_factory = this.get("tokenFactory")?;
    if php::is_callable(&[&token_factory])?.is_truthy() {
        token_factory = php::call_user_func(&[&token_factory, token_storage, storage_registry])?;
        if loose(
            &Value::from(false),
            &Value::from(token_factory.is_a(r"Payum\Core\Security\TokenFactoryInterface")),
        ) {
            return Err(php::exception(
                "LogicException",
                &[&Value::from("Builder returned invalid instance")],
            )?);
        }
    }
    Ok(match token_factory.clone() {
        value if value.is_truthy() => value,
        _ => construct(
            r"Payum\Core\Bridge\PlainPhp\Security\TokenFactory",
            &[token_storage, storage_registry],
        )?,
    })
}

/// `buildGenericTokenFactory()`.
fn build_generic_token_factory(this: &Value, args: &[Value]) -> Outcome {
    let token_factory = &args[0];
    let paths = &args[1];
    let mut generic_token_factory = this.get("genericTokenFactory")?;
    if php::is_callable(&[&generic_token_factory])?.is_truthy() {
        generic_token_factory =
            php::call_user_func(&[&generic_token_factory, token_factory, paths])?;
        if loose(
            &Value::from(false),
            &Value::from(
                generic_token_factory.is_a(r"Payum\Core\Security\GenericTokenFactoryInterface"),
            ),
        ) {
            return Err(php::exception(
                "LogicException",
                &[&Value::from("Builder returned invalid instance")],
            )?);
        }
    }
    Ok(match generic_token_factory.clone() {
        value if value.is_truthy() => value,
        _ => construct(
            r"Payum\Core\Security\GenericTokenFactory",
            &[token_factory, paths],
        )?,
    })
}

/// `buildHttpRequestVerifier()`.
fn build_http_request_verifier(this: &Value, args: &[Value]) -> Outcome {
    let token_storage = &args[0];
    let mut http_request_verifier = this.get("httpRequestVerifier")?;
    if php::is_callable(&[&http_request_verifier])?.is_truthy() {
        http_request_verifier = php::call_user_func(&[&http_request_verifier, token_storage])?;
        if loose(
            &Value::from(false),
            &Value::from(
                http_request_verifier.is_a(r"Payum\Core\Security\HttpRequestVerifierInterface"),
            ),
        ) {
            return Err(php::exception(
                "LogicException",
                &[&Value::from("Builder returned invalid instance")],
            )?);
        }
    }
    Ok(match http_request_verifier.clone() {
        value if value.is_truthy() => value,
        _ => construct(
            r"Payum\Core\Bridge\PlainPhp\Security\HttpRequestVerifier",
            &[token_storage],
        )?,
    })
}

/// `buildCoreGatewayFactory()`.
fn build_core_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let mut config = args[0].clone();
    let mut core_gateway_factory = this.get("coreGatewayFactory")?;
    let storages = this.get("storages")?;
    for (model_class, storage) in storages.pairs()? {
        let extension_name = php::concat(&[
            &Value::from("payum.extension.storage_"),
            &php::strtolower(&[&php::str_replace(&[
                &Value::from(r"\"),
                &Value::from("_"),
                &model_class,
            ])?])?,
        ])?;
        php::assign(
            &mut config,
            &[Some(extension_name.clone())],
            construct(r"Payum\Core\Extension\StorageExtension", &[&storage])?,
        )?;
    }
    if php::is_callable(&[&core_gateway_factory])?.is_truthy() {
        core_gateway_factory = php::call_user_func(&[&core_gateway_factory, &config])?;
        if loose(
            &Value::from(false),
            &Value::from(core_gateway_factory.is_a(r"Payum\Core\GatewayFactoryInterface")),
        ) {
            return Err(php::exception(
                "LogicException",
                &[&Value::from("Builder returned invalid instance")],
            )?);
        }
    }
    Ok(match core_gateway_factory.clone() {
        value if value.is_truthy() => value,
        _ => construct(r"Payum\Core\CoreGatewayFactory", &[&config])?,
    })
}

/// `buildRegistry()`.
fn build_registry(this: &Value, args: &[Value]) -> Outcome {
    let gateways = &args[0];
    let storages = &args[1];
    let gateway_factories = &args[2];
    let mut registry = construct(
        r"Payum\Core\Registry\SimpleRegistry",
        &[gateways, storages, gateway_factories],
    )?;
    registry.call("setAddStorageExtensions", &[&Value::from(false)])?;
    if this.get("gatewayConfigStorage")?.is_truthy() {
        let dynamic_registry = construct(
            r"Payum\Core\Registry\DynamicRegistry",
            &[&this.get("gatewayConfigStorage")?, &registry],
        )?;
        dynamic_registry.call("setBackwardCompatibility", &[&Value::from(false)])?;
        registry = construct(
            r"Payum\Core\Registry\FallbackRegistry",
            &[&dynamic_registry, &registry],
        )?;
    }
    if this.get("mainRegistry")?.is_truthy() {
        registry = construct(
            r"Payum\Core\Registry\FallbackRegistry",
            &[&this.get("mainRegistry")?, &registry],
        )?;
    }
    Ok(registry)
}

/// `buildGatewayFactories()`.
fn build_gateway_factories(this: &Value, args: &[Value]) -> Outcome {
    let core_gateway_factory = &args[0];
    let map = Value::from(
        php_array!["paypal_express_checkout" => r"Payum\Paypal\ExpressCheckout\Nvp\PaypalExpressCheckoutGatewayFactory", "paypal_pro_checkout" => r"Payum\Paypal\ProCheckout\Nvp\PaypalProCheckoutGatewayFactory", "paypal_pro_hosted" => r"Payum\Paypal\ProHosted\Nvp\PaypalProHostedGatewayFactory", "paypal_masspay" => r"Payum\Paypal\Masspay\Nvp\PaypalMasspayGatewayFactory", "paypal_rest" => r"Payum\Paypal\Rest\PaypalRestGatewayFactory", "authorize_net_aim" => r"Payum\AuthorizeNet\Aim\AuthorizeNetAimGatewayFactory", "be2bill_direct" => r"Payum\Be2Bill\Be2BillDirectGatewayFactory", "be2bill_offsite" => r"Payum\Be2Bill\Be2BillOffsiteGatewayFactory", "klarna_checkout" => r"Payum\Klarna\Checkout\KlarnaCheckoutGatewayFactory", "klarna_invoice" => r"Payum\Klarna\Invoice\KlarnaInvoiceGatewayFactory", "offline" => r"Payum\Offline\OfflineGatewayFactory", "payex" => r"Payum\Payex\PayexGatewayFactory", "stripe_checkout" => r"Payum\Stripe\StripeCheckoutGatewayFactory", "stripe_js" => r"Payum\Stripe\StripeJsGatewayFactory", "sofort" => r"Payum\Sofort\SofortGatewayFactory"],
    );
    let mut gateway_factories = Value::from(PhpArray::new());
    for (name, factory_class) in map.pairs()? {
        if php::class_exists(&[&factory_class])?.is_truthy() {
            php::assign(
                &mut gateway_factories,
                &[Some(name.clone())],
                construct(
                    &factory_class.text()?,
                    &[
                        &match this.get("gatewayFactoryConfigs")?.item(&name)? {
                            Value::Null => Value::from(PhpArray::new()),
                            value => value,
                        },
                        core_gateway_factory,
                    ],
                )?,
            )?;
        }
    }
    Ok(gateway_factories)
}

/// `buildAddedGatewayFactories()`.
fn build_added_gateway_factories(this: &Value, args: &[Value]) -> Outcome {
    let core_gateway_factory = &args[0];
    let mut gateway_factories = Value::from(PhpArray::new());
    for (name, mut factory) in this.get("gatewayFactories")?.pairs()? {
        if php::is_callable(&[&factory])?.is_truthy() {
            let config = match this.get("gatewayFactoryConfigs")?.item(&name)? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            };
            factory = php::call_user_func(&[&factory, &config, core_gateway_factory])?;
        }
        php::assign(
            &mut gateway_factories,
            &[Some(name.clone())],
            factory.clone(),
        )?;
    }
    Ok(gateway_factories)
}

/// `buildOmnipayGatewayFactories()`.
fn build_omnipay_gateway_factories(_: &Value, args: &[Value]) -> Outcome {
    let core_gateway_factory = &args[0];
    let mut gateway_factories = Value::from(PhpArray::new());
    if loose(
        &Value::from(false),
        &php::class_exists(&[&Value::from(r"Omnipay\Omnipay")])?,
    ) || loose(
        &Value::from(false),
        &php::class_exists(&[&Value::from(r"Payum\OmnipayBridge\OmnipayGatewayFactory")])?,
    ) {
        return Ok(gateway_factories);
    }
    let factory = call_static(r"Omnipay\Omnipay", "getFactory", &[])?;
    php::assign(
        &mut gateway_factories,
        &[Some("omnipay".into())],
        construct(
            r"Payum\OmnipayBridge\OmnipayGatewayFactory",
            &[
                &Value::from(""),
                &factory,
                &Value::from(PhpArray::new()),
                core_gateway_factory,
            ],
        )?,
    )?;
    php::assign(
        &mut gateway_factories,
        &[Some("omnipay_direct".into())],
        construct(
            r"Payum\OmnipayBridge\OmnipayGatewayFactory",
            &[
                &Value::from(""),
                &factory,
                &Value::from(PhpArray::new()),
                core_gateway_factory,
            ],
        )?,
    )?;
    php::assign(
        &mut gateway_factories,
        &[Some("omnipay_offsite".into())],
        construct(
            r"Payum\OmnipayBridge\OmnipayGatewayFactory",
            &[
                &Value::from(""),
                &factory,
                &Value::from(PhpArray::new()),
                core_gateway_factory,
            ],
        )?,
    )?;
    for (_, type_) in factory.call("getSupportedGateways", &[])?.pairs()? {
        if php::in_array(&[
            &type_,
            &Value::from(php_array![
                "Buckaroo",
                "Alipay Bank",
                "AliPay Dual Func",
                "Alipay Express",
                "Alipay Mobile Express",
                "Alipay Secured",
                "Alipay Wap Express",
                "Cybersource",
                "DataCash",
                "Ecopayz",
                "Neteller",
                "Pacnet",
                "PaymentSense",
                "Realex Remote",
                "SecPay (PayPoint.net)",
                "Sisow",
                "Skrill",
                "YandexMoney",
                "YandexMoneyIndividual"
            ]),
        ])?
        .is_truthy()
        {
            continue;
        }
        php::assign(
            &mut gateway_factories,
            &[Some(php::strtolower(&[&php::concat(&[
                &Value::from("omnipay_"),
                &type_,
            ])?])?)],
            construct(
                r"Payum\OmnipayBridge\OmnipayGatewayFactory",
                &[
                    &type_,
                    &factory,
                    &Value::from(PhpArray::new()),
                    core_gateway_factory,
                ],
            )?,
        )?;
    }
    Ok(gateway_factories)
}

/// `buildOmnipayV3GatewayFactories()`.
fn build_omnipay_v3_gateway_factories(_: &Value, args: &[Value]) -> Outcome {
    let core_gateway_factory = &args[0];
    let mut gateway_factories = Value::from(PhpArray::new());
    if loose(
        &Value::from(false),
        &php::class_exists(&[&Value::from(r"Omnipay\Omnipay")])?,
    ) || loose(
        &Value::from(false),
        &php::class_exists(&[&Value::from(r"Payum\OmnipayV3Bridge\OmnipayGatewayFactory")])?,
    ) {
        return Ok(gateway_factories);
    }
    let factory = call_static(r"Omnipay\Omnipay", "getFactory", &[])?;
    php::assign(
        &mut gateway_factories,
        &[Some("omnipay".into())],
        construct(
            r"Payum\OmnipayV3Bridge\OmnipayGatewayFactory",
            &[
                &factory,
                &Value::from(PhpArray::new()),
                core_gateway_factory,
            ],
        )?,
    )?;
    Ok(gateway_factories)
}
