//! `SimpleMimeTypeGuesser`.
//!
//! Upstream: liip/imagine-bundle/Binary/SimpleMimeTypeGuesser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Binary\SimpleMimeTypeGuesser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Binary\MimeTypeGuesserInterface"])
        .property("protected $mimeTypeGuesser")
        .method("__construct($mimeTypeGuesser)", constructor)
        .method("guess($binary)", guess)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let mime_type_guesser = &args[0];
    if !mime_type_guesser.is_a(r"Symfony\Component\Mime\MimeTypesInterface")
        && !mime_type_guesser
            .is_a(r"Symfony\Component\HttpFoundation\File\MimeType\MimeTypeGuesserInterface")
    {
        return Err(php::exception(
            r"Liip\ImagineBundle\Exception\InvalidArgumentException",
            &[&Value::from(
                r"$mimeTypeGuesser must be an instance of Symfony\Component\Mime\MimeTypeGuesserInterface or Symfony\Component\HttpFoundation\File\MimeType\MimeTypeGuesserInterface",
            )],
        )?);
    }
    // PHP never gives its message about the old interface: the brackets of
    // the condition are in the wrong place.
    this.set("mimeTypeGuesser", mime_type_guesser.clone())?;
    Ok(Value::Null)
}

/// `guess()`.
fn guess(this: &Value, args: &[Value]) -> Outcome {
    let binary = &args[0];
    let tmp_file = php::tempnam(&[
        &php::sys_get_temp_dir(&[])?,
        &Value::from("liip-imagine-bundle"),
    ])?;
    if same(&Value::from(false), &tmp_file) {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Temp file can not be created in \"%s\"."),
                &php::sys_get_temp_dir(&[])?,
            ])?],
        )?);
    }
    match php::attempt(|| {
        php::file_put_contents(&[&tmp_file, binary])?;
        let mime_type = if php::interface_exists(&[&Value::from(
            r"Symfony\Component\Mime\MimeTypesInterface",
        )])?
        .is_truthy()
        {
            this.get("mimeTypeGuesser")?
                .call("guessMimeType", &[&tmp_file])?
        } else {
            this.get("mimeTypeGuesser")?.call("guess", &[&tmp_file])?
        };
        php::unlink(&[&tmp_file])?;
        Ok(mime_type)
    }) {
        Ok(value) => return Ok(value),
        Err(thrown) if php::is_thrown(&thrown, &["Exception"]) => {
            let e = php::caught(thrown);
            php::unlink(&[&tmp_file])?;
            return Err(php::to_thrown(&e));
        }
        Err(thrown) => return Err(thrown),
    }
}
