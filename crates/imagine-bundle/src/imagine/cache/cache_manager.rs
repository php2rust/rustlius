//! `CacheManager`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Cache/CacheManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Cache\CacheManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Liip\ImagineBundle\Binary\BinaryInterface",
            r"Liip\ImagineBundle\Imagine\Cache\Resolver\ResolverInterface",
            r"Liip\ImagineBundle\Imagine\Filter\FilterConfiguration",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("protected $filterConfig")
        .property("protected $router")
        .property("protected $resolvers = []")
        .property("protected $signer")
        .property("protected $dispatcher")
        .property("protected $defaultResolver")
        .property("private $webpGenerate")
        .method(
            "__construct(\
                 FilterConfiguration $filterConfig, RouterInterface $router, SignerInterface \
                 $signer, EventDispatcherInterface $dispatcher, $defaultResolver = null, \
                 $webpGenerate = false)",
            constructor,
        )
        .method(
            "addResolver($filter, ResolverInterface $resolver): void",
            add_resolver,
        )
        .method(
            "getBrowserPath(\
                 $path, $filter, array $runtimeConfig = [], $resolver = null, $referenceType = \
                 0)",
            get_browser_path,
        )
        .method(
            "getRuntimePath($path, array $runtimeConfig)",
            get_runtime_path,
        )
        .method(
            "generateUrl(\
                 $path, $filter, array $runtimeConfig = [], $resolver = null, $referenceType = \
                 0)",
            generate_url,
        )
        .method("isStored($path, $filter, $resolver = null)", is_stored)
        .method("resolve($path, $filter, $resolver = null)", resolve)
        .method(
            "store(BinaryInterface $binary, $path, $filter, $resolver = null): void",
            store,
        )
        .method("remove($paths = null, $filters = null): void", remove)
        .method("protected getResolver($filter, $resolver)", get_resolver)
        .method(
            "private assertPathDoesNotTraverse(string $path): void",
            assert_path_does_not_traverse,
        )
        .method(
            "private dispatchWithBC(object $event, string $eventName): void",
            dispatch_with_bc,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let filter_config = &args[0];
    let router = &args[1];
    let signer = &args[2];
    let dispatcher = &args[3];
    let default_resolver = &args[4];
    let webp_generate = &args[5];
    this.set("filterConfig", filter_config.clone())?;
    this.set("router", router.clone())?;
    this.set("signer", signer.clone())?;
    this.set("dispatcher", dispatcher.clone())?;
    this.set(
        "defaultResolver",
        match default_resolver.clone() {
            value if value.is_truthy() => value,
            _ => "default".into(),
        },
    )?;
    this.set("webpGenerate", webp_generate.clone())?;
    Ok(Value::Null)
}

/// `addResolver()`.
fn add_resolver(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    let resolver = &args[1];
    this.assign_item("resolvers", &[Some(filter.clone())], resolver.clone())?;
    if resolver.is_a(r"Liip\ImagineBundle\Imagine\Cache\CacheManagerAwareInterface") {
        resolver.call("setCacheManager", &[this])?;
    }
    Ok(Value::Null)
}

/// `getBrowserPath()`.
fn get_browser_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    let runtime_config = &args[2];
    let resolver = &args[3];
    let reference_type = &args[4];
    if runtime_config.is_truthy() {
        let rc_path = this.call("getRuntimePath", &[path, runtime_config])?;
        return Ok(
            if !this.get("webpGenerate")?.is_truthy()
                && this
                    .call("isStored", &[&rc_path, filter, resolver])?
                    .is_truthy()
            {
                this.call("resolve", &[&rc_path, filter, resolver])?
            } else {
                this.call(
                    "generateUrl",
                    &[path, filter, runtime_config, resolver, reference_type],
                )?
            },
        );
    }
    Ok(
        if !this.get("webpGenerate")?.is_truthy()
            && this
                .call("isStored", &[path, filter, resolver])?
                .is_truthy()
        {
            this.call("resolve", &[path, filter, resolver])?
        } else {
            this.call(
                "generateUrl",
                &[
                    path,
                    filter,
                    &Value::from(PhpArray::new()),
                    resolver,
                    reference_type,
                ],
            )?
        },
    )
}

/// `getRuntimePath()`.
fn get_runtime_path(this: &Value, args: &[Value]) -> Outcome {
    let mut path = args[0].clone();
    let runtime_config = &args[1];
    path = php::ltrim(&[&path, &Value::from("/")])?;
    php::concat(&[
        &Value::from("rc/"),
        &this.get("signer")?.call("sign", &[&path, runtime_config])?,
        &Value::from("/"),
        &path,
    ])
}

/// `generateUrl()`.
fn generate_url(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    let runtime_config = &args[2];
    let resolver = &args[3];
    let reference_type = &args[4];
    let filter_url;
    let mut params = Value::from(
        php_array!["path" => php::ltrim(&[path, &Value::from("/")])?, "filter" => filter.clone()],
    );
    if resolver.is_truthy() {
        php::assign(&mut params, &[Some("resolver".into())], resolver.clone())?;
    }
    if runtime_config.is_truthy() {
        php::assign(
            &mut params,
            &[Some("filters".into())],
            runtime_config.clone(),
        )?;
        php::assign(
            &mut params,
            &[Some("hash".into())],
            this.get("signer")?.call("sign", &[path, runtime_config])?,
        )?;
        filter_url = this.get("router")?.call(
            "generate",
            &[
                &Value::from("liip_imagine_filter_runtime"),
                &params,
                reference_type,
            ],
        )?;
    } else {
        filter_url = this.get("router")?.call(
            "generate",
            &[&Value::from("liip_imagine_filter"), &params, reference_type],
        )?;
    }
    Ok(filter_url)
}

/// `isStored()`.
fn is_stored(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    let resolver = &args[2];
    this.call("assertPathDoesNotTraverse", &[path])?;
    this.call("getResolver", &[filter, resolver])?
        .call("isStored", &[path, filter])
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    let resolver = &args[2];
    this.call("assertPathDoesNotTraverse", &[path])?;
    let pre_event = construct(
        r"Liip\ImagineBundle\Events\CacheResolveEvent",
        &[path, filter],
    )?;
    this.call(
        "dispatchWithBC",
        &[&pre_event, &Value::from("liip_imagine.pre_resolve")],
    )?;
    let url = this
        .call(
            "getResolver",
            &[&pre_event.call("getFilter", &[])?, resolver],
        )?
        .call(
            "resolve",
            &[
                &pre_event.call("getPath", &[])?,
                &pre_event.call("getFilter", &[])?,
            ],
        )?;
    let post_event = construct(
        r"Liip\ImagineBundle\Events\CacheResolveEvent",
        &[
            &pre_event.call("getPath", &[])?,
            &pre_event.call("getFilter", &[])?,
            &url,
        ],
    )?;
    this.call(
        "dispatchWithBC",
        &[&post_event, &Value::from("liip_imagine.post_resolve")],
    )?;
    post_event.call("getUrl", &[])
}

/// `store()`.
fn store(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let path = &args[1];
    let filter = &args[2];
    let resolver = &args[3];
    this.call("assertPathDoesNotTraverse", &[path])?;
    this.call(
        "dispatchWithBC",
        &[
            &construct(
                r"Liip\ImagineBundle\Events\CacheStoreEvent",
                &[binary, path, filter, resolver],
            )?,
            &Value::from("liip_imagine.pre_store"),
        ],
    )?;
    this.call("getResolver", &[filter, resolver])?
        .call("store", &[binary, path, filter])?;
    this.call(
        "dispatchWithBC",
        &[
            &construct(
                r"Liip\ImagineBundle\Events\CacheStoreEvent",
                &[binary, path, filter, resolver],
            )?,
            &Value::from("liip_imagine.post_store"),
        ],
    )?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let mut paths = args[0].clone();
    let mut filters = args[1].clone();
    let mut resolver;
    if filters.is_null() {
        filters = php::array_keys(&[&this.get("filterConfig")?.call("all", &[])?])?;
    } else if !php::is_array(&[&filters])?.is_truthy() {
        filters = Value::from(php_array![filters.clone()]);
    }
    if !php::is_array(&[&paths])?.is_truthy() {
        paths = Value::from(php_array![paths.clone()]);
    }
    paths = php::array_filter(&[&paths])?;
    filters = php::array_filter(&[&filters])?;
    for (_, path) in paths.pairs()? {
        this.call("assertPathDoesNotTraverse", &[&path])?;
    }
    if this.get("webpGenerate")?.is_truthy() && !same(&Value::from(PhpArray::new()), &paths) {
        let webp_paths = php::array_map(&[
            &php::closure(move |args| {
                let path = &args[0];
                php::concat(&[path, &Value::from(".webp")])
            }),
            &paths,
        ])?;
        paths = php::array_values(&[&php::array_unique(&[&php::array_merge(&[
            &paths,
            &webp_paths,
        ])?])?])?;
    }
    this.call(
        "dispatchWithBC",
        &[
            &construct(
                r"Liip\ImagineBundle\Events\CacheRemoveEvent",
                &[&paths, &filters],
            )?,
            &Value::from("liip_imagine.pre_remove"),
        ],
    )?;
    let mut mapping = construct("SplObjectStorage", &[])?;
    for (_, filter) in filters.pairs()? {
        resolver = this.call("getResolver", &[&filter, &Value::Null])?;
        let mut list = if mapping.has_item(&resolver)? {
            mapping.item(&resolver)?
        } else {
            Value::from(PhpArray::new())
        };
        php::assign(&mut list, &[None], filter)?;
        php::assign(&mut mapping, &[Some(resolver.clone())], list.clone())?;
    }
    for (_, resolver) in mapping.pairs()? {
        resolver.call("remove", &[&paths, &mapping.item(&resolver)?])?;
    }
    this.call(
        "dispatchWithBC",
        &[
            &construct(
                r"Liip\ImagineBundle\Events\CacheRemoveEvent",
                &[&paths, &filters],
            )?,
            &Value::from("liip_imagine.post_remove"),
        ],
    )?;
    Ok(Value::Null)
}

/// `getResolver()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
#[expect(clippy::needless_late_init, reason = "the same steps as in PHP")]
fn get_resolver(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    let resolver = &args[1];
    let resolver_name;
    if resolver.is_truthy() {
        resolver_name = resolver.clone();
    } else {
        let config = this.get("filterConfig")?.call("get", &[filter])?;
        resolver_name = if config.item(&Value::from("cache"))?.is_truthy() {
            config.item(&Value::from("cache"))?
        } else {
            this.get("defaultResolver")?
        };
    }
    if !this.get("resolvers")?.has_item(&resolver_name)? {
        return Err(php::exception(
            "OutOfBoundsException",
            &[&php::sprintf(&[
                &Value::from("Could not find resolver \"%s\" for \"%s\" filter type"),
                &resolver_name,
                filter,
            ])?],
        )?);
    }
    this.get("resolvers")?.item(&resolver_name)
}

/// `assertPathDoesNotTraverse()`.
fn assert_path_does_not_traverse(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    if call_static(
        r"Liip\ImagineBundle\Imagine\Cache\Helper\PathHelper",
        "containsTraversal",
        &[path],
    )?
    .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from(
                    "Source image was searched with '%s' outside of the defined root path",
                ),
                path,
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `dispatchWithBC()`.
fn dispatch_with_bc(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let event_name = &args[1];
    if this
        .get("dispatcher")?
        .is_a(r"Symfony\Contracts\EventDispatcher\EventDispatcherInterface")
    {
        this.get("dispatcher")?
            .call("dispatch", &[event, event_name])?;
    } else {
        this.get("dispatcher")?
            .call("dispatch", &[event_name, event])?;
    }
    Ok(Value::Null)
}
