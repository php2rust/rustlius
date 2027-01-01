//! `PngquantPostProcessor`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/PostProcessor/PngquantPostProcessor.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\PngquantPostProcessor";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\AbstractPostProcessor")
        .import(&[r"Liip\ImagineBundle\Binary\BinaryInterface"])
        .property("protected $quality")
        .method(
            "__construct($executablePath = '/usr/bin/pngquant', $quality = [80, 100])",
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
            r"Liip\ImagineBundle\Imagine\Filter\PostProcessor\PngquantPostProcessor::setQuality",
        )],
    )?;
    this.set("quality", quality.clone())?;
    Ok(this.clone())
}

/// `process()`.
fn process(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let options = &args[1];
    if !this.call("isBinaryTypePngImage", &[binary])?.is_truthy() {
        return Ok(binary.clone());
    }
    let mut arguments = this.call("getProcessArguments", &[options])?;
    php::assign(&mut arguments, &[None], "-".into())?;
    let process = this.call("createProcess", &[&arguments, options])?;
    process.call("setInput", &[&binary.call("getContent", &[])?])?;
    process.call("run", &[])?;
    if !this
        .call(
            "isSuccessfulProcess",
            &[
                &process,
                &Value::from(php_array![0, 98, 99]),
                &Value::from(PhpArray::new()),
            ],
        )?
        .is_truthy()
    {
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
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn get_process_arguments(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let mut quality;
    let mut arguments = Value::from(php_array![this.get("executablePath")?]);
    if ({
        quality = match options.item(&Value::from("quality"))? {
            Value::Null => this.get("quality")?,
            value => value,
        };
        quality.clone()
    })
    .is_truthy()
    {
        if php::is_string(&[&quality])?.is_truthy()
            && !same(
                &Value::from(false),
                &php::mb_strpos(&[&quality, &Value::from("-")])?,
            )
        {
            php::trigger_error(&[
                &php::concat(&[
                    &Value::from(
                        "Passing the \"quality\" option as a string was deprecated in 2.2 and ",
                    ),
                    &Value::from(
                        "will be removed in 3.0. Instead, pass wither an integer representing the max \
                 value or an array ",
                    ),
                    &Value::from("representing the minimum and maximum values."),
                ])?,
                &Value::from(16384),
            ])?;
            quality = php::array_map(&[
                &php::closure(move |args| {
                    let q = &args[0];
                    Ok(php::intval(q))
                }),
                &php::explode(&[&Value::from("-"), &quality])?,
            ])?;
        }
        if !php::is_array(&[&quality])?.is_truthy() {
            quality = Value::from(php_array![0, php::intval(&quality)]);
        }
        if same(&Value::from(1), &php::count(&[&quality])?) {
            php::array_unshift(&mut quality, &[&Value::from(0)])?;
        }
        if ops::less(
            &quality.item(&Value::from(1))?,
            &quality.item(&Value::from(0))?,
        ) {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from(
                        "the \"quality\" option cannot have a greater minimum value value than maximum \
                 quality value",
                    ),
                    options,
                ],
            )?);
        }
        if !php::in_array(&[
            &quality.item(&Value::from(0))?,
            &php::range(&[&Value::from(0), &Value::from(100)])?,
            &Value::from(true),
        ])?
        .is_truthy()
            || !php::in_array(&[
                &quality.item(&Value::from(1))?,
                &php::range(&[&Value::from(0), &Value::from(100)])?,
                &Value::from(true),
            ])?
            .is_truthy()
        {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from(
                        "the \"quality\" option value(s) must be an int between 0 and 100",
                    ),
                    options,
                ],
            )?);
        }
        php::assign(&mut arguments, &[None], "--quality".into())?;
        php::assign(
            &mut arguments,
            &[None],
            php::sprintf(&[
                &Value::from("%d-%d"),
                &quality.item(&Value::from(0))?,
                &quality.item(&Value::from(1))?,
            ])?,
        )?;
    }
    if options.has_item(&Value::from("speed"))? {
        if !php::in_array(&[
            &options.item(&Value::from("speed"))?,
            &php::range(&[&Value::from(1), &Value::from(11)])?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from("the \"speed\" option must be an int between 1 and 11"),
                    options,
                ],
            )?);
        }
        php::assign(&mut arguments, &[None], "--speed".into())?;
        php::assign(
            &mut arguments,
            &[None],
            options.item(&Value::from("speed"))?,
        )?;
    }
    if options.has_item(&Value::from("dithering"))? {
        if same(
            &Value::from(false),
            &options.item(&Value::from("dithering"))?,
        ) {
            php::assign(&mut arguments, &[None], "--nofs".into())?;
        } else if !ops::less(&options.item(&Value::from("dithering"))?, &Value::from(0))
            && !ops::less(&Value::from(1), &options.item(&Value::from("dithering"))?)
        {
            php::assign(&mut arguments, &[None], "--floyd".into())?;
            php::assign(
                &mut arguments,
                &[None],
                options.item(&Value::from("dithering"))?,
            )?;
        } else if !same(
            &Value::from(true),
            &options.item(&Value::from("dithering"))?,
        ) {
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\PostProcessor\InvalidOptionException",
                &[
                    &Value::from(
                        "the \"dithering\" option must be a float between 0 and 1 or a bool",
                    ),
                    options,
                ],
            )?);
        }
    }
    Ok(arguments)
}
