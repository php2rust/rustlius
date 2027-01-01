//! `WebPathResolver`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Cache/Resolver/WebPathResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Cache\Resolver\WebPathResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Cache\Resolver\ResolverInterface"])
        .import(&[
            r"Liip\ImagineBundle\Binary\BinaryInterface",
            r"Symfony\Component\Filesystem\Filesystem",
            r"Symfony\Component\Routing\RequestContext",
        ])
        .property("protected $filesystem")
        .property("protected $requestContext")
        .property("protected $webRoot")
        .property("protected $cachePrefix")
        .property("protected $cacheRoot")
        .method(
            "__construct(\
                 Filesystem $filesystem, RequestContext $requestContext, $webRootDir, \
                 $cachePrefix = 'media/cache')",
            constructor,
        )
        .method("resolve($path, $filter)", resolve)
        .method("isStored($path, $filter)", is_stored)
        .method(
            "store(BinaryInterface $binary, $path, $filter): void",
            store,
        )
        .method("remove(array $paths, array $filters): void", remove)
        .method("protected getFilePath($path, $filter)", get_file_path)
        .method("protected getFileUrl($path, $filter)", get_file_url)
        .method("protected getBaseUrl()", get_base_url)
        .method("private getFullPath($path, $filter)", get_full_path)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let filesystem = &args[0];
    let request_context = &args[1];
    let web_root_dir = &args[2];
    let cache_prefix = &args[3];
    this.set("filesystem", filesystem.clone())?;
    this.set("requestContext", request_context.clone())?;
    this.set(
        "webRoot",
        php::rtrim(&[
            &php::str_replace(&[&Value::from("//"), &Value::from("/"), web_root_dir])?,
            &Value::from("/"),
        ])?,
    )?;
    this.set(
        "cachePrefix",
        php::ltrim(&[
            &php::str_replace(&[&Value::from("//"), &Value::from("/"), cache_prefix])?,
            &Value::from("/"),
        ])?,
    )?;
    this.set(
        "cacheRoot",
        php::concat(&[
            &this.get("webRoot")?,
            &Value::from("/"),
            &this.get("cachePrefix")?,
        ])?,
    )?;
    Ok(Value::Null)
}

/// `resolve()`.
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    php::sprintf(&[
        &Value::from("%s/%s"),
        &php::rtrim(&[&this.call("getBaseUrl", &[])?, &Value::from("/")])?,
        &php::ltrim(&[
            &this.call("getFileUrl", &[path, filter])?,
            &Value::from("/"),
        ])?,
    ])
}

/// `isStored()`.
fn is_stored(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    php::is_file(&[&this.call("getFilePath", &[path, filter])?])
}

/// `store()`.
fn store(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let path = &args[1];
    let filter = &args[2];
    this.get("filesystem")?.call(
        "dumpFile",
        &[
            &this.call("getFilePath", &[path, filter])?,
            &binary.call("getContent", &[])?,
        ],
    )?;
    Ok(Value::Null)
}

/// `remove()`.
fn remove(this: &Value, args: &[Value]) -> Outcome {
    let paths = &args[0];
    let filters = &args[1];
    if !paths.is_truthy() && !filters.is_truthy() {
        return Ok(Value::Null);
    }
    if !paths.is_truthy() {
        let mut filters_cache_dir = Value::from(PhpArray::new());
        for (_, filter) in filters.pairs()? {
            php::assign(
                &mut filters_cache_dir,
                &[None],
                php::concat(&[&this.get("cacheRoot")?, &Value::from("/"), &filter])?,
            )?;
        }
        this.get("filesystem")?
            .call("remove", &[&filters_cache_dir])?;
        return Ok(Value::Null);
    }
    for (_, path) in paths.pairs()? {
        for (_, filter) in filters.pairs()? {
            this.get("filesystem")?
                .call("remove", &[&this.call("getFilePath", &[&path, &filter])?])?;
        }
    }
    Ok(Value::Null)
}

/// `getFilePath()`.
fn get_file_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    php::concat(&[
        &this.get("webRoot")?,
        &Value::from("/"),
        &this.call("getFullPath", &[path, filter])?,
    ])
}

/// `getFileUrl()`.
fn get_file_url(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let filter = &args[1];
    call_static(
        r"Liip\ImagineBundle\Imagine\Cache\Helper\PathHelper",
        "filePathToUrlPath",
        &[&this.call("getFullPath", &[path, filter])?],
    )
}

/// `getBaseUrl()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn get_base_url(this: &Value, _: &[Value]) -> Outcome {
    let mut port = "".into();
    if same(
        &Value::from("https"),
        &this.get("requestContext")?.call("getScheme", &[])?,
    ) && !same(
        &Value::from(443),
        &this.get("requestContext")?.call("getHttpsPort", &[])?,
    ) {
        port = php::concat(&[
            &Value::from(":"),
            &this.get("requestContext")?.call("getHttpsPort", &[])?,
        ])?;
    }
    if same(
        &Value::from("http"),
        &this.get("requestContext")?.call("getScheme", &[])?,
    ) && !same(
        &Value::from(80),
        &this.get("requestContext")?.call("getHttpPort", &[])?,
    ) {
        port = php::concat(&[
            &Value::from(":"),
            &this.get("requestContext")?.call("getHttpPort", &[])?,
        ])?;
    }
    let mut base_url = this.get("requestContext")?.call("getBaseUrl", &[])?;
    if same(
        &Value::from(".php"),
        &php::mb_substr(&[
            &this.get("requestContext")?.call("getBaseUrl", &[])?,
            &Value::from(-4),
        ])?,
    ) {
        base_url = php::pathinfo(&[
            &this.get("requestContext")?.call("getBaseurl", &[])?,
            &Value::from(1),
        ])?;
    }
    base_url = php::rtrim(&[&base_url, &Value::from(r"/\")])?;
    php::sprintf(&[
        &Value::from("%s://%s%s%s"),
        &this.get("requestContext")?.call("getScheme", &[])?,
        &this.get("requestContext")?.call("getHost", &[])?,
        &port,
        &base_url,
    ])
}

/// `getFullPath()`.
fn get_full_path(this: &Value, args: &[Value]) -> Outcome {
    let mut path = args[0].clone();
    let filter = &args[1];
    path = php::str_replace(&[&Value::from("://"), &Value::from("---"), &path])?;
    php::concat(&[
        &this.get("cachePrefix")?,
        &Value::from("/"),
        filter,
        &Value::from("/"),
        &php::ltrim(&[&path, &Value::from("/")])?,
    ])
}
