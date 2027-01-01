//! `CwebpPostProcessor`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/PostProcessor/CwebpPostProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\CwebpPostProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor")
        .import(&[
            r"Liip\ImagineBundle\Binary\BinaryInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("protected $q")
        .property("protected $alphaQ")
        .property("protected $m")
        .property("protected $alphaFilter")
        .property("protected $alphaMethod")
        .property("protected $exact")
        .property("protected $metadata")
        .property("private $resolver")
        .method(
            "__construct(\
                 string $executablePath = '/usr/bin/cwebp', ?string $temporaryRootPath = null, \
                 ?int $q = null, ?int $alphaQ = null, ?int $m = null, ?string $alphaFilter = \
                 null, ?int $alphaMethod = null, ?bool $exact = null, array $metadata = [])",
            constructor,
        )
        .method(
            "process(BinaryInterface $binary, array $options = []): BinaryInterface",
            process,
        )
        .method(
            "protected isBinaryTypeWebpImage(BinaryInterface $binary): bool",
            is_binary_type_webp_image,
        )
        .method(
            "protected configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method(
            "protected getProcessArguments(array $options = []): array",
            get_process_arguments,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let executable_path = &args[0];
    let temporary_root_path = &args[1];
    let q = &args[2];
    let alpha_q = &args[3];
    let m = &args[4];
    let alpha_filter = &args[5];
    let alpha_method = &args[6];
    let exact = &args[7];
    let metadata = &args[8];
    this.call_of(
        r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor",
        "__construct",
        &[executable_path, temporary_root_path],
    )?;
    this.set("q", q.clone())?;
    this.set("alphaQ", alpha_q.clone())?;
    this.set("m", m.clone())?;
    this.set("alphaFilter", alpha_filter.clone())?;
    this.set("alphaMethod", alpha_method.clone())?;
    this.set("exact", exact.clone())?;
    this.set("metadata", metadata.clone())?;
    this.set(
        "resolver",
        construct(r"Symfony\Component\OptionsResolver\OptionsResolver", &[])?,
    )?;
    this.call("configureOptions", &[&this.get("resolver")?])?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let options = &args[1];
    if !this.call("isBinaryTypeWebpImage", &[binary])?.is_truthy() {
        return Ok(binary.clone());
    }
    let file = this.call(
        "writeTemporaryFile",
        &[
            binary,
            options,
            &Value::from("imagine-post-processor-cwebp"),
        ],
    )?;
    let mut arguments = this.call("getProcessArguments", &[options])?;
    php::assign(&mut arguments, &[None], file.clone())?;
    php::assign(&mut arguments, &[None], "-o".into())?;
    php::assign(&mut arguments, &[None], "-".into())?;
    let process = this.call("createProcess", &[&arguments, options])?;
    process.call("run", &[])?;
    if !this.call("isSuccessfulProcess", &[&process])?.is_truthy() {
        php::unlink(&[&file])?;
        return Err(php::exception(
            r"Symfony\Component\Process\Exception\ProcessFailedException",
            &[&process],
        )?);
    }
    let result = construct(
        r"Liip\ImagineBundle\Model\Binary",
        &[
            &process.call("getOutput", &[])?,
            &binary.call("getMimeType", &[])?,
            &binary.call("getFormat", &[])?,
        ],
    )?;
    php::unlink(&[&file])?;
    Ok(result)
}

/// `isBinaryTypeWebpImage()`.
fn is_binary_type_webp_image(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    this.call(
        "isBinaryTypeMatch",
        &[binary, &Value::from(php_array!["image/webp"])],
    )
}

/// `configureOptions()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver
        .call("setDefault", &[&Value::from("q"), &this.get("q")?])?
        .call(
            "setAllowedTypes",
            &[&Value::from("q"), &Value::from(php_array!["null", "int"])],
        )?
        .call(
            "setAllowedValues",
            &[
                &Value::from("q"),
                &php::closure(move |args| {
                    let value = &args[0];
                    if value.is_null() {
                        return Ok(Value::from(true));
                    }
                    Ok(Value::from(
                        !ops::less(value, &Value::from(0)) && !ops::less(&Value::from(100), value),
                    ))
                }),
            ],
        )?;
    resolver
        .call(
            "setDefault",
            &[&Value::from("alphaQ"), &this.get("alphaQ")?],
        )?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("alphaQ"),
                &Value::from(php_array!["null", "int"]),
            ],
        )?
        .call(
            "setAllowedValues",
            &[
                &Value::from("alphaQ"),
                &php::closure(move |args| {
                    let value = &args[0];
                    if value.is_null() {
                        return Ok(Value::from(true));
                    }
                    Ok(Value::from(
                        !ops::less(value, &Value::from(0)) && !ops::less(&Value::from(100), value),
                    ))
                }),
            ],
        )?;
    resolver
        .call("setDefault", &[&Value::from("m"), &this.get("m")?])?
        .call(
            "setAllowedTypes",
            &[&Value::from("m"), &Value::from(php_array!["null", "int"])],
        )?
        .call(
            "setAllowedValues",
            &[
                &Value::from("m"),
                &php::closure(move |args| {
                    let value = &args[0];
                    if value.is_null() {
                        return Ok(Value::from(true));
                    }
                    Ok(Value::from(
                        !ops::less(value, &Value::from(0)) && !ops::less(&Value::from(6), value),
                    ))
                }),
            ],
        )?;
    resolver
        .call(
            "setDefault",
            &[&Value::from("alphaFilter"), &this.get("alphaFilter")?],
        )?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("alphaFilter"),
                &Value::from(php_array!["null", "string"]),
            ],
        )?
        .call(
            "setAllowedValues",
            &[
                &Value::from("alphaFilter"),
                &Value::from(php_array![Value::Null, "none", "fast", "best"]),
            ],
        )?;
    resolver
        .call(
            "setDefault",
            &[&Value::from("alphaMethod"), &this.get("alphaMethod")?],
        )?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("alphaMethod"),
                &Value::from(php_array!["null", "int"]),
            ],
        )?
        .call(
            "setAllowedValues",
            &[
                &Value::from("alphaMethod"),
                &Value::from(php_array![Value::Null, 0, 1]),
            ],
        )?;
    resolver
        .call("setDefault", &[&Value::from("exact"), &this.get("exact")?])?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("exact"),
                &Value::from(php_array!["null", "bool"]),
            ],
        )?;
    resolver
        .call(
            "setDefault",
            &[&Value::from("metadata"), &this.get("metadata")?],
        )?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("metadata"),
                &Value::from(php_array!["null", "array"]),
            ],
        )?
        .call(
            "setAllowedValues",
            &[
                &Value::from("metadata"),
                &php::closure(move |args| {
                    let value = &args[0];
                    if value.is_null() {
                        return Ok(Value::from(true));
                    }
                    for (_, metadata) in value.pairs()? {
                        if !php::in_array(&[
                            &metadata,
                            &Value::from(php_array!["all", "none", "exif", "icc", "xmp"]),
                            &Value::from(true),
                        ])?
                        .is_truthy()
                        {
                            return Ok(Value::from(false));
                        }
                    }
                    Ok(Value::from(true))
                }),
            ],
        )?;
    Ok(Value::Null)
}

/// `getProcessArguments()`.
fn get_process_arguments(this: &Value, args: &[Value]) -> Outcome {
    let mut options = args[0].clone();
    options = this.get("resolver")?.call("resolve", &[&options])?;
    let mut arguments = Value::from(php_array![this.get("executablePath")?]);
    let q = options.item(&Value::from("q"))?;
    if q.is_truthy() {
        php::assign(&mut arguments, &[None], "-q".into())?;
        php::assign(&mut arguments, &[None], q)?;
    }
    let alpha_q = options.item(&Value::from("alphaQ"))?;
    if alpha_q.is_truthy() {
        php::assign(&mut arguments, &[None], "-alpha_q".into())?;
        php::assign(&mut arguments, &[None], alpha_q)?;
    }
    let m = options.item(&Value::from("m"))?;
    if m.is_truthy() {
        php::assign(&mut arguments, &[None], "-m".into())?;
        php::assign(&mut arguments, &[None], m)?;
    }
    let alpha_filter = options.item(&Value::from("alphaFilter"))?;
    if alpha_filter.is_truthy() {
        php::assign(&mut arguments, &[None], "-alpha_filter".into())?;
        php::assign(&mut arguments, &[None], alpha_filter)?;
    }
    let alpha_method = options.item(&Value::from("alphaMethod"))?;
    if !alpha_method.is_null() {
        php::assign(&mut arguments, &[None], "-alpha_method".into())?;
        php::assign(&mut arguments, &[None], alpha_method)?;
    }
    if options.item(&Value::from("exact"))?.is_truthy() {
        php::assign(&mut arguments, &[None], "-exact".into())?;
    }
    let metadata = options.item(&Value::from("metadata"))?;
    if metadata.is_truthy() {
        php::assign(&mut arguments, &[None], "-metadata".into())?;
        php::assign(
            &mut arguments,
            &[None],
            php::implode(&[&Value::from(","), &metadata])?,
        )?;
    }
    Ok(arguments)
}
