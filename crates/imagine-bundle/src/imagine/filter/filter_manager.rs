//! `FilterManager`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/FilterManager.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\FilterManager";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Imagine\Image\ImageInterface",
            r"Imagine\Image\ImagineInterface",
            r"Liip\ImagineBundle\Binary\BinaryInterface",
            r"Liip\ImagineBundle\Binary\MimeTypeGuesserInterface",
            r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface",
            r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\PostProcessorInterface",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
        ])
        .property("protected $filterConfig")
        .property("protected $imagine")
        .property("protected $mimeTypeGuesser")
        .property("protected $loaders = []")
        .property("protected $postProcessors = []")
        .property("private $dispatcher")
        .method(
            "__construct(\
                 FilterConfiguration $filterConfig, ImagineInterface $imagine, \
                 MimeTypeGuesserInterface $mimeTypeGuesser, ?EventDispatcherInterface \
                 $dispatcher = null)",
            constructor,
        )
        .method(
            "addLoader(string $filter, LoaderInterface $loader): void",
            add_loader,
        )
        .method(
            "addPostProcessor(string $name, PostProcessorInterface $postProcessor): void",
            add_post_processor,
        )
        .getter(
            "getFilterConfiguration(): FilterConfiguration",
            "filterConfig",
        )
        .method(
            "apply(BinaryInterface $binary, array $config): BinaryInterface",
            apply,
        )
        .method(
            "applyFilters(BinaryInterface $binary, array $config): BinaryInterface",
            apply_filters,
        )
        .method(
            "applyFilter(BinaryInterface $binary, $filter, array $runtimeConfig = [])",
            apply_filter,
        )
        .method(
            "applyPostProcessors(BinaryInterface $binary, array $config): BinaryInterface",
            apply_post_processors,
        )
        .method(
            "private exportConfiguredImageBinary(\
                 BinaryInterface $binary, ImageInterface $image, array $config): \
                 BinaryInterface",
            export_configured_image_binary,
        )
        .method(
            "private sanitizeFilters(array $filters): array",
            sanitize_filters,
        )
        .method(
            "private sanitizePostProcessors(array $processors): array",
            sanitize_post_processors,
        )
        .method(
            "private destroyImage(ImageInterface $image): void",
            destroy_image,
        )
        .method(
            "private dispatchEvent(object $event, string $eventName): void",
            dispatch_event,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let filter_config = &args[0];
    let imagine = &args[1];
    let mime_type_guesser = &args[2];
    let dispatcher = &args[3];
    this.set("filterConfig", filter_config.clone())?;
    this.set("imagine", imagine.clone())?;
    this.set("mimeTypeGuesser", mime_type_guesser.clone())?;
    this.set("dispatcher", dispatcher.clone())?;
    Ok(Value::Null)
}

/// `addLoader()`.
fn add_loader(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    let loader = &args[1];
    this.assign_item("loaders", &[Some(filter.clone())], loader.clone())?;
    Ok(Value::Null)
}

/// `addPostProcessor()`.
fn add_post_processor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let post_processor = &args[1];
    this.assign_item(
        "postProcessors",
        &[Some(name.clone())],
        post_processor.clone(),
    )?;
    Ok(Value::Null)
}

/// `apply()`.
fn apply(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let mut config = args[1].clone();
    config = ops::add(
        &config,
        &Value::from(php_array!["quality" => 100, "animated" => false]),
    )?;
    this.call(
        "applyPostProcessors",
        &[&this.call("applyFilters", &[binary, &config])?, &config],
    )
}

/// `applyFilters()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn apply_filters(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let config = &args[1];
    let mut image;
    if binary.is_a(r"Liip\ImagineBundle\Binary\FileBinaryInterface") {
        image = this
            .get("imagine")?
            .call("open", &[&binary.call("getPath", &[])?])?;
    } else {
        image = this
            .get("imagine")?
            .call("load", &[&binary.call("getContent", &[])?])?;
    }
    for (name, options) in this
        .call(
            "sanitizeFilters",
            &[&match config.item(&Value::from("filters"))? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            }],
        )?
        .pairs()?
    {
        let event = construct(r"Liip\ImagineBundle\Events\FilterEvent", &[&name, &options])?;
        this.call(
            "dispatchEvent",
            &[&event, &Value::from("liip_imagine.pre_filter")],
        )?;
        let prior = image.clone();
        let outcome = php::attempt(|| {
            image = this
                .get("loaders")?
                .item(&name)?
                .call("load", &[&image, &options])?;
            Ok(())
        });
        this.call(
            "dispatchEvent",
            &[
                &construct(r"Liip\ImagineBundle\Events\FilterEvent", &[&name, &options])?,
                &Value::from("liip_imagine.post_filter"),
            ],
        )?;
        match outcome {
            Ok(()) => {}
            Err(thrown) => return Err(thrown),
        }
        if !same(&prior, &image) {
            this.call("destroyImage", &[&prior])?;
        }
    }
    this.call("exportConfiguredImageBinary", &[binary, &image, config])
}

/// `applyFilter()`.
fn apply_filter(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let filter = &args[1];
    let runtime_config = &args[2];
    let config = php::array_replace_recursive(&[
        &this
            .call("getFilterConfiguration", &[])?
            .call("get", &[filter])?,
        runtime_config,
    ])?;
    this.call("apply", &[binary, &config])
}

/// `applyPostProcessors()`.
fn apply_post_processors(this: &Value, args: &[Value]) -> Outcome {
    let mut binary = args[0].clone();
    let config = &args[1];
    for (name, options) in this
        .call(
            "sanitizePostProcessors",
            &[&match config.item(&Value::from("post_processors"))? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            }],
        )?
        .pairs()?
    {
        let event = construct(r"Liip\ImagineBundle\Events\FilterEvent", &[&name, &options])?;
        this.call(
            "dispatchEvent",
            &[&event, &Value::from("liip_imagine.pre_post_processor")],
        )?;
        let outcome = php::attempt(|| {
            binary = this
                .get("postProcessors")?
                .item(&name)?
                .call("process", &[&binary, &options])?;
            Ok(())
        });
        this.call(
            "dispatchEvent",
            &[
                &construct(r"Liip\ImagineBundle\Events\FilterEvent", &[&name, &options])?,
                &Value::from("liip_imagine.post_post_processor"),
            ],
        )?;
        match outcome {
            Ok(()) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    Ok(binary)
}

/// `exportConfiguredImageBinary()`.
fn export_configured_image_binary(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let image = &args[1];
    let config = &args[2];
    let mut filtered_string = Value::Null;
    let mut options = Value::from(php_array!["quality" => config.item(&Value::from("quality"))?]);
    if this.get("imagine")?.is_a(r"Imagine\Vips\Imagine") {
        for (_, quality_option) in Value::from(php_array![
            "jpeg_quality",
            "png_quality",
            "webp_quality",
            "heif_quality",
            "avif_quality",
            "jxl_quality"
        ])
        .pairs()?
        {
            php::assign(
                &mut options,
                &[Some(quality_option.clone())],
                match config.item(&quality_option)? {
                    Value::Null => config.item(&Value::from("quality"))?,
                    value => value,
                },
            )?;
        }
    }
    if config.has_item(&Value::from("jpeg_quality"))? {
        php::assign(
            &mut options,
            &[Some("jpeg_quality".into())],
            config.item(&Value::from("jpeg_quality"))?,
        )?;
    }
    if config.has_item(&Value::from("png_compression_level"))? {
        php::assign(
            &mut options,
            &[Some("png_compression_level".into())],
            config.item(&Value::from("png_compression_level"))?,
        )?;
    }
    if config.has_item(&Value::from("png_compression_filter"))? {
        php::assign(
            &mut options,
            &[Some("png_compression_filter".into())],
            config.item(&Value::from("png_compression_filter"))?,
        )?;
    }
    if same(&Value::from("gif"), &binary.call("getFormat", &[])?)
        && config.item(&Value::from("animated"))?.is_truthy()
    {
        php::assign(
            &mut options,
            &[Some("animated".into())],
            config.item(&Value::from("animated"))?,
        )?;
    }
    let mut filtered_format = match config.item(&Value::from("format"))? {
        Value::Null => binary.call("getFormat", &[])?,
        value => value,
    };
    match php::attempt(|| {
        filtered_string = image.call("get", &[&filtered_format, &options])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["Exception"]) => {
            let exception = php::caught(thrown);
            if !same(&Value::from("webp"), &filtered_format)
                || !php::array_key_exists(&[&Value::from("animated"), &options])?.is_truthy()
                || !same(&Value::from(true), &options.item(&Value::from("animated"))?)
            {
                return Err(php::to_thrown(&exception));
            }
            filtered_format = "gif".into();
            filtered_string = image.call("get", &[&filtered_format, &options])?;
        }
        Err(thrown) => return Err(thrown),
    }
    this.call("destroyImage", &[image])?;
    construct(
        r"Liip\ImagineBundle\Model\Binary",
        &[
            &filtered_string,
            &if same(&filtered_format, &binary.call("getFormat", &[])?) {
                binary.call("getMimeType", &[])?
            } else {
                this.get("mimeTypeGuesser")?
                    .call("guess", &[&filtered_string])?
            },
            &filtered_format,
        ],
    )
}

/// `sanitizeFilters()`.
fn sanitize_filters(this: &Value, args: &[Value]) -> Outcome {
    let filters = &args[0];
    let sanitized = php::array_filter(&[
        filters,
        &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let name = &args[0];
                Ok(Value::from(this.get("loaders")?.has_item(name)?))
            })
        },
        &Value::from(2),
    ])?;
    if !same(&php::count(&[filters])?, &php::count(&[&sanitized])?) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Could not find filter(s): %s"),
                &php::implode(&[
                    &Value::from(", "),
                    &php::array_map(&[
                        &php::closure(move |args| {
                            let name = &args[0];
                            php::sprintf(&[&Value::from("\"%s\""), name])
                        }),
                        &php::array_diff(&[
                            &php::array_keys(&[filters])?,
                            &php::array_keys(&[&sanitized])?,
                        ])?,
                    ])?,
                ])?,
            ])?],
        )?);
    }
    Ok(sanitized)
}

/// `sanitizePostProcessors()`.
fn sanitize_post_processors(this: &Value, args: &[Value]) -> Outcome {
    let processors = &args[0];
    let sanitized = php::array_filter(&[
        processors,
        &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let name = &args[0];
                Ok(Value::from(this.get("postProcessors")?.has_item(name)?))
            })
        },
        &Value::from(2),
    ])?;
    if !same(&php::count(&[processors])?, &php::count(&[&sanitized])?) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Could not find post processor(s): %s"),
                &php::implode(&[
                    &Value::from(", "),
                    &php::array_map(&[
                        &php::closure(move |args| {
                            let name = &args[0];
                            php::sprintf(&[&Value::from("\"%s\""), name])
                        }),
                        &php::array_diff(&[
                            &php::array_keys(&[processors])?,
                            &php::array_keys(&[&sanitized])?,
                        ])?,
                    ])?,
                ])?,
            ])?],
        )?);
    }
    Ok(sanitized)
}

/// `destroyImage()`.
fn destroy_image(_: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    if php::method_exists(&[image, &Value::from("__destruct")])?.is_truthy() {
        image.call("__destruct", &[])?;
    }
    Ok(Value::Null)
}

/// `dispatchEvent()`.
fn dispatch_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let event_name = &args[1];
    if this.get("dispatcher")?.is_null() {
        return Ok(Value::Null);
    }
    this.get("dispatcher")?
        .call("dispatch", &[event, event_name])?;
    Ok(Value::Null)
}
