//! `JpegOptimPostProcessor`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/PostProcessor/JpegOptimPostProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\JpegOptimPostProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor")
        .import(&[r"Liip\ImagineBundle\Binary\BinaryInterface"])
        .property("protected $strip")
        .property("protected $quality")
        .property("protected $progressive")
        .method(
            "__construct(\
                 $executablePath = '/usr/bin/jpegoptim', $strip = true, $quality = null, \
                 $progressive = true, $temporaryRootPath = null)",
            constructor,
        )
        .method("setMax($maxQuality)", set_max)
        .method("setProgressive($progressive)", set_progressive)
        .method("setStripAll($strip)", set_strip_all)
        .method(
            "process(BinaryInterface $binary, array $options = []): BinaryInterface",
            process,
        )
        .method(
            "private getProcessArguments(array $options = []): array",
            get_process_arguments,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let executable_path = &args[0];
    let strip = &args[1];
    let quality = &args[2];
    let progressive = &args[3];
    let temporary_root_path = &args[4];
    this.call_of(
        r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor",
        "__construct",
        &[executable_path, temporary_root_path],
    )?;
    this.set("strip", strip.clone())?;
    this.set("quality", quality.clone())?;
    this.set("progressive", progressive.clone())?;
    Ok(Value::Null)
}

/// `setMax()`.
fn set_max(this: &Value, args: &[Value]) -> Outcome {
    let max_quality = &args[0];
    this.call(
        "triggerSetterMethodDeprecation",
        &[&Value::from(
            r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\JpegOptimPostProcessor::setMax",
        )],
    )?;
    this.set("quality", max_quality.clone())?;
    Ok(this.clone())
}

/// `setProgressive()`.
fn set_progressive(this: &Value, args: &[Value]) -> Outcome {
    let progressive = &args[0];
    this.call("triggerSetterMethodDeprecation", &[&Value::from(r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\JpegOptimPostProcessor::setProgressive")])?;
    this.set("progressive", progressive.clone())?;
    Ok(this.clone())
}

/// `setStripAll()`.
fn set_strip_all(this: &Value, args: &[Value]) -> Outcome {
    let strip = &args[0];
    this.call(
        "triggerSetterMethodDeprecation",
        &[&Value::from(
            r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\JpegOptimPostProcessor::setStripAll",
        )],
    )?;
    this.set("strip", strip.clone())?;
    Ok(this.clone())
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let options = &args[1];
    if !this.call("isBinaryTypeJpgImage", &[binary])?.is_truthy() {
        return Ok(binary.clone());
    }
    let file = this.call(
        "writeTemporaryFile",
        &[
            binary,
            options,
            &Value::from("imagine-post-processor-jpegoptim"),
        ],
    )?;
    let mut arguments = this.call("getProcessArguments", &[options])?;
    let value = file.clone();
    php::assign(&mut arguments, &[None], value)?;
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
            &php::file_get_contents(&[&file])?,
            &binary.call("getMimeType", &[])?,
            &binary.call("getFormat", &[])?,
        ],
    )?;
    php::unlink(&[&file])?;
    Ok(result)
}

/// `getProcessArguments()`.
fn get_process_arguments(this: &Value, args: &[Value]) -> Outcome {
    let mut options = args[0].clone();
    let quality;
    let mut arguments = Value::from(php_array![this.get("executablePath")?]);
    if (match options.item(&Value::from("strip_all"))? {
        Value::Null => this.get("strip")?,
        value => value,
    })
    .is_truthy()
    {
        let value = "--strip-all".into();
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("max"))? {
        php::trigger_error(&[
            &php::concat(&[
                &Value::from(
                    "The \"max\" option was deprecated in 2.2 and will be removed in 3.0. ",
                ),
                &Value::from("Instead, use the \"quality\" option."),
            ])?,
            &Value::from(16384),
        ])?;
        if options.has_item(&Value::from("quality"))? {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from("the \"max\" and \"quality\" options cannot both be set"),
                    &options,
                ],
            )?);
        }
        let value = options.item(&Value::from("max"))?;
        php::assign(&mut options, &[Some("quality".into())], value)?;
    }
    if ({
        quality = match options.item(&Value::from("quality"))? {
            Value::Null => this.get("quality")?,
            value => value,
        };
        quality.clone()
    })
    .is_truthy()
    {
        if !php::in_array(&[
            &quality,
            &php::range(&[&Value::from(0), &Value::from(100)])?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from("the \"quality\" option must be an int between 0 and 100"),
                    &options,
                ],
            )?);
        }
        let value = php::sprintf(&[&Value::from("--max=%d"), &quality])?;
        php::assign(&mut arguments, &[None], value)?;
    }
    if (match options.item(&Value::from("progressive"))? {
        Value::Null => this.get("progressive")?,
        value => value,
    })
    .is_truthy()
    {
        let value = "--all-progressive".into();
        php::assign(&mut arguments, &[None], value)?;
    } else {
        let value = "--all-normal".into();
        php::assign(&mut arguments, &[None], value)?;
    }
    Ok(arguments)
}
