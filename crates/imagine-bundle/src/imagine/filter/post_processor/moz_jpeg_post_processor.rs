//! `MozJpegPostProcessor`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/PostProcessor/MozJpegPostProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\MozJpegPostProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor")
        .import(&[r"Liip\ImagineBundle\Binary\BinaryInterface"])
        .property("protected $quality")
        .method(
            "__construct($executablePath = '/opt/mozjpeg/bin/cjpeg', $quality = null)",
            constructor,
        )
        .method("setQuality($quality)", set_quality)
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
    let quality = &args[1];
    this.call_of(
        r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor",
        "__construct",
        &[executable_path],
    )?;
    this.set("quality", quality.clone())?;
    Ok(Value::Null)
}

/// `setQuality()`.
fn set_quality(this: &Value, args: &[Value]) -> Outcome {
    let quality = &args[0];
    this.call(
        "triggerSetterMethodDeprecation",
        &[&Value::from(
            r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\MozJpegPostProcessor::setQuality",
        )],
    )?;
    this.set("quality", quality.clone())?;
    Ok(this.clone())
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let options = &args[1];
    if !this.call("isBinaryTypeJpgImage", &[binary])?.is_truthy() {
        return Ok(binary.clone());
    }
    let arguments = this.call("getProcessArguments", &[options])?;
    let process = this.call("createProcess", &[&arguments, options])?;
    process.call("setInput", &[&binary.call("getContent", &[])?])?;
    process.call("run", &[])?;
    if !this.call("isSuccessfulProcess", &[&process])?.is_truthy() {
        return Err(php::exception(
            r"Symfony\Component\Process\Exception\ProcessFailedException",
            &[&process],
        )?);
    }
    construct(
        r"Liip\ImagineBundle\Model\Binary",
        &[
            &process.call("getOutput", &[])?,
            &binary.call("getMimeType", &[])?,
            &binary.call("getFormat", &[])?,
        ],
    )
}

/// `getProcessArguments()`.
fn get_process_arguments(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let quant_table;
    let quality;
    let mut arguments = Value::from(php_array![this.get("executablePath")?]);
    if ({
        quant_table = match options.item(&Value::from("quant_table"))? {
            Value::Null => Value::from(2),
            value => value,
        };
        quant_table.clone()
    })
    .is_truthy()
    {
        php::assign(&mut arguments, &[None], "-quant-table".into())?;
        php::assign(&mut arguments, &[None], quant_table.clone())?;
    }
    if (match options.item(&Value::from("optimise"))? {
        Value::Null => Value::from(true),
        value => value,
    })
    .is_truthy()
    {
        php::assign(&mut arguments, &[None], "-optimise".into())?;
    }
    if !({
        quality = match options.item(&Value::from("quality"))? {
            Value::Null => this.get("quality")?,
            value => value,
        };
        quality.clone()
    })
    .is_null()
    {
        php::assign(&mut arguments, &[None], "-quality".into())?;
        php::assign(&mut arguments, &[None], quality.clone())?;
    }
    Ok(arguments)
}
