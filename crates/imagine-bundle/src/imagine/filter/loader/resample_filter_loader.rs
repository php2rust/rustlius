//! `ResampleFilterLoader`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Filter/Loader/ResampleFilterLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Filter\Loader\ResampleFilterLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Filter\Loader\LoaderInterface"])
        .import(&[
            r"Imagine\Image\ImageInterface",
            r"Imagine\Image\ImagineInterface",
        ])
        .property("private $imagine")
        .setter("__construct(ImagineInterface $imagine)", "imagine")
        .method("load(ImageInterface $image, array $options = [])", load)
        .method("private getTemporaryFile($path)", get_temporary_file)
        .method("private delTemporaryFile($file): void", del_temporary_file)
        .method(
            "private getImagineSaveOptions(array $options)",
            get_imagine_save_options,
        )
        .method("private resolveOptions(array $options)", resolve_options)
        .register();
}

/// `load()`.
fn load(this: &Value, args: &[Value]) -> Outcome {
    let mut image = args[0].clone();
    let mut options = args[1].clone();
    options = this.call("resolveOptions", &[&options])?;
    let tmp_file = this.call(
        "getTemporaryFile",
        &[&options.item(&Value::from("temp_dir"))?],
    )?;
    match php::attempt(|| {
        image.call(
            "save",
            &[&tmp_file, &this.call("getImagineSaveOptions", &[&options])?],
        )?;
        image = this.get("imagine")?.call("open", &[&tmp_file])?;
        this.call("delTemporaryFile", &[&tmp_file])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["Exception"]) => {
            let exception = php::caught(thrown);
            this.call("delTemporaryFile", &[&tmp_file])?;
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\Imagine\Filter\LoadFilterException",
                &[
                    &Value::from("Unable to save/open file in resample filter loader."),
                    &exception.call("getCode", &[])?,
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(image)
}

/// `getTemporaryFile()`.
fn get_temporary_file(_: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let file;
    if !php::is_dir(&[path])?.is_truthy()
        || same(&Value::from(false), &{
            file = php::tempnam(&[path, &Value::from("liip-imagine-bundle")])?;
            file.clone()
        })
    {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Unable to create temporary file in \"%s\" base path."),
                path,
            ])?],
        )?);
    }
    Ok(file)
}

/// `delTemporaryFile()`.
fn del_temporary_file(_: &Value, args: &[Value]) -> Outcome {
    let file = &args[0];
    if php::file_exists(&[file])?.is_truthy() {
        php::unlink(&[file])?;
    }
    Ok(Value::Null)
}

/// `getImagineSaveOptions()`.
fn get_imagine_save_options(_: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let mut save_options = Value::from(
        php_array!["resolution-units" => options.item(&Value::from("unit"))?, "resolution-x" => options.item(&Value::from("x"))?, "resolution-y" => options.item(&Value::from("y"))?],
    );
    if options.has_item(&Value::from("filter"))? {
        php::assign(
            &mut save_options,
            &[Some("resampling-filter".into())],
            options.item(&Value::from("filter"))?,
        )?;
    }
    Ok(save_options)
}

/// `resolveOptions()`.
fn resolve_options(_: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    let resolver = construct(r"Symfony\Component\OptionsResolver\OptionsResolver", &[])?;
    resolver.call(
        "setRequired",
        &[&Value::from(php_array!["x", "y", "unit", "temp_dir"])],
    )?;
    resolver.call("setDefined", &[&Value::from(php_array!["filter"])])?;
    resolver.call(
        "setDefault",
        &[&Value::from("temp_dir"), &php::sys_get_temp_dir(&[])?],
    )?;
    resolver.call(
        "setDefault",
        &[&Value::from("filter"), &Value::from("UNDEFINED")],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("x"), &Value::from(php_array!["int", "float"])],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("y"), &Value::from(php_array!["int", "float"])],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("temp_dir"), &Value::from(php_array!["string"])],
    )?;
    resolver.call(
        "setAllowedTypes",
        &[&Value::from("filter"), &Value::from(php_array!["string"])],
    )?;
    resolver.call(
        "setAllowedValues",
        &[&Value::from("unit"), &Value::from(php_array!["ppi", "ppc"])],
    )?;
    resolver.call(
        "setNormalizer",
        &[
            &Value::from("filter"),
            &php::closure(move |args| {
                let value = &args[1];
                let mut constant;
                for (_, format) in Value::from(php_array![
                    r"\Imagine\Image\ImageInterface::FILTER_%s",
                    r"\Imagine\Image\ImageInterface::%s",
                    "%s"
                ])
                .pairs()?
                {
                    if php::defined(&[&{
                        constant = php::sprintf(&[&format, &php::mb_strtoupper(&[value])?])?;
                        constant.clone()
                    }])?
                    .is_truthy()
                        || php::defined(&[&{
                            constant = php::sprintf(&[&format, value])?;
                            constant.clone()
                        }])?
                        .is_truthy()
                    {
                        return php::constant(&[&constant]);
                    }
                }
                Err(php::exception(
                    r"Liip\ImagineBundle\Exception\InvalidArgumentException",
                    &[&Value::from(
                        "Invalid value for \"filter\" option: must be a valid constant resolvable \
                 using one of formats \"\\Imagine\\Image\\ImageInterface::FILTER_%s\", \
                 \"\\Imagine\\Image\\ImageInterface::%s\", or \"%s\".",
                    )],
                )?)
            }),
        ],
    )?;
    match php::attempt(|| resolver.call("resolve", &[options])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\OptionsResolver\Exception\ExceptionInterface"],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Liip\ImagineBundle\Exception\InvalidArgumentException",
                &[
                    &php::sprintf(&[
                        &Value::from("Invalid option(s) passed to %s::load()."),
                        &Value::from(
                            r"Liip\ImagineBundle\Imagine\Filter\Loader\ResampleFilterLoader",
                        ),
                    ])?,
                    &exception.call("getCode", &[])?,
                    &exception,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
}
