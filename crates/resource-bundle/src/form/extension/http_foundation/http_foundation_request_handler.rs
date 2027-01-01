//! `HttpFoundationRequestHandler`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/Extension/HttpFoundation/HttpFoundationRequestHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ResourceBundle\Form\Extension\HttpFoundation\HttpFoundationRequestHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\RequestHandlerInterface"])
        .import(&[
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\Util\ServerParams",
        ])
        .property("private ServerParams $serverParams")
        .method(
            "__construct(?ServerParams $serverParams = null)",
            constructor,
        )
        .method(
            "handleRequest(FormInterface $form, mixed $request = null): void",
            handle_request,
        )
        .method("isFileUpload(mixed $data): bool", is_file_upload)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let server_params = &args[0];
    this.set(
        "serverParams",
        match server_params.clone() {
            value if value.is_truthy() => value,
            _ => construct(r"Symfony\Component\Form\Util\ServerParams", &[])?,
        },
    )?;
    Ok(Value::Null)
}

/// `handleRequest()`.
fn handle_request(this: &Value, args: &[Value]) -> Outcome {
    let form = &args[0];
    let request = &args[1];
    let data;
    let params;
    let files;
    if !request.is_a(r"Symfony\Component\HttpFoundation\Request") {
        return Err(php::exception(
            r"Symfony\Component\Form\Exception\UnexpectedTypeException",
            &[
                request,
                &Value::from(r"Symfony\Component\HttpFoundation\Request"),
            ],
        )?);
    }
    let name = form.call("getName", &[])?;
    let method = request.call("getMethod", &[])?;
    if same(&Value::from("GET"), &method)
        || same(&Value::from("HEAD"), &method)
        || same(&Value::from("TRACE"), &method)
    {
        if same(&Value::from(""), &name) {
            data = request.get("query")?.call("all", &[])?;
        } else {
            if !request.get("query")?.call("has", &[&name])?.is_truthy() {
                return Ok(Value::Null);
            }
            data = request.get("query")?.call("all", &[])?.item(&name)?;
        }
    } else {
        if this
            .get("serverParams")?
            .call("hasPostMaxSizeBeenExceeded", &[])?
            .is_truthy()
        {
            form.call("submit", &[&Value::Null, &Value::from(false)])?;
            let upload_max_size_message_callable = form
                .call("getConfig", &[])?
                .call("getOption", &[&Value::from("upload_max_size_message")])?;
            assert::is_callable(&[&upload_max_size_message_callable])?;
            let upload_max_size_message =
                php::call_user_func(&[&upload_max_size_message_callable])?;
            assert::string(&[&upload_max_size_message])?;
            form.call("addError", &[&construct(r"Symfony\Component\Form\FormError", &[&upload_max_size_message, &Value::Null, &Value::from(php_array!["{{ max }}" => this.get("serverParams")?.call("getNormalizedIniPostMaxSize", &[])?])])?])?;
            return Ok(Value::Null);
        }
        if same(&Value::from(""), &name) {
            params = request.get("request")?.call("all", &[])?;
            files = request.get("files")?.call("all", &[])?;
        } else if request.get("request")?.call("has", &[&name])?.is_truthy()
            || request.get("files")?.call("has", &[&name])?.is_truthy()
        {
            let default = if form
                .call("getConfig", &[])?
                .call("getCompound", &[])?
                .is_truthy()
            {
                Value::from(PhpArray::new())
            } else {
                Value::Null
            };
            params = match request.get("request")?.call("all", &[])?.item(&name)? {
                Value::Null => default.clone(),
                value => value,
            };
            files = request.get("files")?.call("get", &[&name, &default])?;
        } else {
            return Ok(Value::Null);
        }
        if php::is_array(&[&params])?.is_truthy() && php::is_array(&[&files])?.is_truthy() {
            data = php::array_replace_recursive(&[&params, &files])?;
        } else {
            data = match params.clone() {
                value if value.is_truthy() => value,
                _ => files.clone(),
            };
        }
    }
    form.call(
        "submit",
        &[&data, &Value::from(!same(&Value::from("PATCH"), &method))],
    )?;
    Ok(Value::Null)
}

/// `isFileUpload()`.
fn is_file_upload(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    Ok(Value::from(
        data.is_a(r"Symfony\Component\HttpFoundation\File\File"),
    ))
}
