//! `OptiPngPostProcessor`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/PostProcessor/OptiPngPostProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\OptiPngPostProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor")
        .import(&[r"Liip\ImagineBundle\Binary\BinaryInterface"])
        .property("protected $level")
        .property("protected $strip")
        .method(
            "__construct(\
                 $executablePath = '/usr/bin/optipng', $level = 7, $strip = true, \
                 $temporaryRootPath = null)",
            constructor,
        )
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
    let level = &args[1];
    let strip = &args[2];
    let temporary_root_path = &args[3];
    this.call_of(
        r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor",
        "__construct",
        &[executable_path, temporary_root_path],
    )?;
    this.set("level", level.clone())?;
    this.set("strip", strip.clone())?;
    Ok(Value::Null)
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let options = &args[1];
    if !this.call("isBinaryTypePngImage", &[binary])?.is_truthy() {
        return Ok(binary.clone());
    }
    let file = this.call(
        "writeTemporaryFile",
        &[
            binary,
            options,
            &Value::from("imagine-post-processor-optipng"),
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
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn get_process_arguments(this: &Value, args: &[Value]) -> Outcome {
    let mut options = args[0].clone();
    let level;
    let strip;
    let mut arguments = Value::from(php_array![this.get("executablePath")?]);
    if !({
        level = match options.item(&Value::from("level"))? {
            Value::Null => this.get("level")?,
            value => value,
        };
        level.clone()
    })
    .is_null()
    {
        if !php::in_array(&[
            &level,
            &php::range(&[&Value::from(0), &Value::from(7)])?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from("the \"level\" option must be an int between 0 and 7"),
                    &options,
                ],
            )?);
        }
        let value = php::sprintf(&[&Value::from("-o%d"), &level])?;
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("strip_all"))? {
        php::trigger_error(&[
            &php::concat(&[
                &Value::from(
                    "The \"strip_all\" option was deprecated in 2.2 and will be removed in 3.0. ",
                ),
                &Value::from("Instead, use the \"strip\" option."),
            ])?,
            &Value::from(16384),
        ])?;
        if options.has_item(&Value::from("strip"))? {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from("the \"strip\" and \"strip_all\" options cannot both be set"),
                    &options,
                ],
            )?);
        }
        let value = options.item(&Value::from("strip_all"))?;
        php::assign(&mut options, &[Some("strip".into())], value)?;
    }
    if ({
        strip = match options.item(&Value::from("strip"))? {
            Value::Null => this.get("strip")?,
            value => value,
        };
        strip.clone()
    })
    .is_truthy()
    {
        let value = "-strip".into();
        php::assign(&mut arguments, &[None], value)?;
        let value = if same(&Value::from(true), &strip) {
            "all".into()
        } else {
            strip.clone()
        };
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("snip"))?
        && same(&Value::from(true), &options.item(&Value::from("snip"))?)
    {
        let value = "-snip".into();
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("preserve_attributes"))?
        && same(
            &Value::from(true),
            &options.item(&Value::from("preserve_attributes"))?,
        )
    {
        let value = "-preserve".into();
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("interlace_type"))? {
        if !php::in_array(&[
            &options.item(&Value::from("interlace_type"))?,
            &php::range(&[&Value::from(0), &Value::from(1)])?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from("the \"interlace_type\" option must be either 0 or 1"),
                    &options,
                ],
            )?);
        }
        let value = "-i".into();
        php::assign(&mut arguments, &[None], value)?;
        let value = options.item(&Value::from("interlace_type"))?;
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("no_bit_depth_reductions"))?
        && same(
            &Value::from(true),
            &options.item(&Value::from("no_bit_depth_reductions"))?,
        )
    {
        let value = "-nb".into();
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("no_color_type_reductions"))?
        && same(
            &Value::from(true),
            &options.item(&Value::from("no_color_type_reductions"))?,
        )
    {
        let value = "-nc".into();
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("no_palette_reductions"))?
        && same(
            &Value::from(true),
            &options.item(&Value::from("no_palette_reductions"))?,
        )
    {
        let value = "-np".into();
        php::assign(&mut arguments, &[None], value)?;
    }
    if options.has_item(&Value::from("no_reductions"))?
        && same(
            &Value::from(true),
            &options.item(&Value::from("no_reductions"))?,
        )
    {
        let value = "-nx".into();
        php::assign(&mut arguments, &[None], value)?;
    }
    Ok(arguments)
}
