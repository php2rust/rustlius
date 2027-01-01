//! `AbstractPostProcessor`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/PostProcessor/AbstractPostProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\PostProcessorInterface"])
        .import(&[
            r"Liip\ImagineBundle\Binary\BinaryInterface",
            r"Symfony\Component\Process\Process",
        ])
        .property("protected $executablePath")
        .property("protected $temporaryRootPath")
        .property("private $filesystem")
        .method(
            "__construct(string $executablePath, ?string $temporaryRootPath = null)",
            constructor,
        )
        .method(
            "protected createProcess(array $arguments = [], array $options = []): Process",
            create_process,
        )
        .method(
            "protected isBinaryTypeJpgImage(BinaryInterface $binary): bool",
            is_binary_type_jpg_image,
        )
        .method(
            "protected isBinaryTypePngImage(BinaryInterface $binary): bool",
            is_binary_type_png_image,
        )
        .method(
            "protected isBinaryTypeMatch(BinaryInterface $binary, array $types): bool",
            is_binary_type_match,
        )
        .method(
            "protected writeTemporaryFile(\
                 BinaryInterface $binary, array $options = [], ?string $prefix = null): string",
            write_temporary_file,
        )
        .method(
            "protected acquireTemporaryFilePath(array $options, ?string $prefix = null): string",
            acquire_temporary_file_path,
        )
        .method(
            "protected isSuccessfulProcess(\
                 Process $process, array $validReturns = [0], array $errors = ['ERROR']): bool",
            is_successful_process,
        )
        .method(
            "protected triggerSetterMethodDeprecation(string $method): void",
            trigger_setter_method_deprecation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let executable_path = &args[0];
    let temporary_root_path = &args[1];
    this.set("executablePath", executable_path.clone())?;
    this.set("temporaryRootPath", temporary_root_path.clone())?;
    this.set(
        "filesystem",
        construct(r"Symfony\Component\Filesystem\Filesystem", &[])?,
    )?;
    Ok(Value::Null)
}

/// `createProcess()`.
fn create_process(_: &Value, args: &[Value]) -> Outcome {
    let arguments = &args[0];
    let options = &args[1];
    let process = construct(r"Symfony\Component\Process\Process", &[arguments])?;
    if !options.has_item(&Value::from("process"))? {
        return Ok(process);
    }
    if options
        .item(&Value::from("process"))?
        .has_item(&Value::from("timeout"))?
    {
        process.call(
            "setTimeout",
            &[&options
                .item(&Value::from("process"))?
                .item(&Value::from("timeout"))?],
        )?;
    }
    if options
        .item(&Value::from("process"))?
        .has_item(&Value::from("working_directory"))?
    {
        process.call(
            "setWorkingDirectory",
            &[&options
                .item(&Value::from("process"))?
                .item(&Value::from("working_directory"))?],
        )?;
    }
    if options
        .item(&Value::from("process"))?
        .has_item(&Value::from("environment_variables"))?
        && php::is_array(&[&options
            .item(&Value::from("process"))?
            .item(&Value::from("environment_variables"))?])?
        .is_truthy()
    {
        process.call(
            "setEnv",
            &[&options
                .item(&Value::from("process"))?
                .item(&Value::from("environment_variables"))?],
        )?;
    }
    Ok(process)
}

/// `isBinaryTypeJpgImage()`.
fn is_binary_type_jpg_image(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    this.call(
        "isBinaryTypeMatch",
        &[binary, &Value::from(php_array!["image/jpeg", "image/jpg"])],
    )
}

/// `isBinaryTypePngImage()`.
fn is_binary_type_png_image(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    this.call(
        "isBinaryTypeMatch",
        &[binary, &Value::from(php_array!["image/png"])],
    )
}

/// `isBinaryTypeMatch()`.
fn is_binary_type_match(_: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let types = &args[1];
    php::in_array(&[&binary.call("getMimeType", &[])?, types, &Value::from(true)])
}

/// `writeTemporaryFile()`.
fn write_temporary_file(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let options = &args[1];
    let prefix = &args[2];
    let temporary = this.call("acquireTemporaryFilePath", &[options, prefix])?;
    if binary.is_a(r"Liip\ImagineBundle\Binary\FileBinaryInterface") {
        this.get("filesystem")?.call(
            "copy",
            &[
                &binary.call("getPath", &[])?,
                &temporary,
                &Value::from(true),
            ],
        )?;
    } else {
        this.get("filesystem")?
            .call("dumpFile", &[&temporary, &binary.call("getContent", &[])?])?;
    }
    Ok(temporary)
}

/// `acquireTemporaryFilePath()`.
fn acquire_temporary_file_path(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let prefix = &args[1];
    let file;
    let root = match match options.item(&Value::from("temp_dir"))? {
        Value::Null => this.get("temporaryRootPath")?,
        value => value,
    } {
        value if value.is_truthy() => value,
        _ => php::sys_get_temp_dir(&[])?,
    };
    if !php::is_dir(&[&root])?.is_truthy() {
        match php::attempt(|| {
            this.get("filesystem")?.call("mkdir", &[&root])?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Symfony\Component\Filesystem\Exception\IOException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    if same(&Value::from(false), &{
        file = php::tempnam(&[
            &root,
            &match prefix.clone() {
                value if value.is_truthy() => value,
                _ => "post-processor".into(),
            },
        ])?;
        file.clone()
    }) {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Temporary file cannot be created in \"%s\""),
                &root,
            ])?],
        )?);
    }
    Ok(file)
}

/// `isSuccessfulProcess()`.
fn is_successful_process(_: &Value, args: &[Value]) -> Outcome {
    let process = &args[0];
    let valid_returns = &args[1];
    let errors = &args[2];
    if ops::less(&Value::from(0), &php::count(&[valid_returns])?)
        && !php::in_array(&[
            &process.call("getExitCode", &[])?,
            valid_returns,
            &Value::from(true),
        ])?
        .is_truthy()
    {
        return Ok(Value::from(false));
    }
    for (_, string) in errors.pairs()? {
        if !same(
            &Value::from(false),
            &php::mb_strpos(&[&process.call("getOutput", &[])?, &string])?,
        ) {
            return Ok(Value::from(false));
        }
    }
    Ok(Value::from(true))
}

/// `triggerSetterMethodDeprecation()`.
fn trigger_setter_method_deprecation(_: &Value, args: &[Value]) -> Outcome {
    let method = &args[0];
    php::trigger_error(&[
        &php::sprintf(&[
            &php::concat(&[
                &Value::from(
                    "The %s() method was deprecated in 2.2 and will be removed in 3.0. You must ",
                ),
                &Value::from(
                    "setup the class state via its __construct() method. You can still pass \
                 filter-specific options to the ",
                ),
                &Value::from("process() method to overwrite behavior."),
            ])?,
            method,
        ])?,
        &Value::from(16384),
    ])?;
    Ok(Value::Null)
}
