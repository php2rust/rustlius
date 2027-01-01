//! `ControllerTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ControllerTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn controller(class: Class) -> Class {
    class
        .method("protected has(string $id): bool", has)
        .method("protected get(string $id)", get)
        .method(
            "protected generateUrl(\
                 string $route, array $parameters = [], int $referenceType = 1): string",
            generate_url,
        )
        .method(
            "protected forward(\
                 string $controller, array $path = [], array $query = []): \
                 \\Symfony\\Component\\HttpFoundation\\Response",
            forward,
        )
        .method(
            "protected redirect(\
                 string $url, int $status = 302): \
                 \\Symfony\\Component\\HttpFoundation\\RedirectResponse",
            redirect,
        )
        .method(
            "protected redirectToRoute(\
                 string $route, array $parameters = [], int $status = 302): \
                 \\Symfony\\Component\\HttpFoundation\\RedirectResponse",
            redirect_to_route,
        )
        .method(
            "protected json(\
                 $data, int $status = 200, array $headers = [], array $context = []): \
                 \\Symfony\\Component\\HttpFoundation\\JsonResponse",
            json,
        )
        .method(
            "protected file(\
                 $file, ?string $fileName = null, string $disposition = 'attachment'): \
                 \\Symfony\\Component\\HttpFoundation\\BinaryFileResponse",
            file,
        )
        .method("protected addFlash(string $type, $message)", add_flash)
        .method(
            "protected isGranted($attributes, $subject = null): bool",
            is_granted,
        )
        .method(
            "protected denyAccessUnlessGranted(\
                 $attributes, $subject = null, string $message = 'Access Denied.')",
            deny_access_unless_granted,
        )
        .method(
            "protected renderView(string $view, array $parameters = []): string",
            render_view,
        )
        .method(
            "protected render(\
                 string $view, array $parameters = [], \
                 ?\\Symfony\\Component\\HttpFoundation\\Response $response = null, ?int \
                 $responseCode = null): \\Symfony\\Component\\HttpFoundation\\Response",
            render,
        )
        .method(
            "protected stream(\
                 string $view, array $parameters = [], \
                 ?\\Symfony\\Component\\HttpFoundation\\StreamedResponse $response = null): \
                 \\Symfony\\Component\\HttpFoundation\\StreamedResponse",
            stream,
        )
        .method(
            "protected createNotFoundException(\
                 string $message = 'Not Found', ?\\Throwable $previous = null): \
                 \\Symfony\\Component\\HttpKernel\\Exception\\NotFoundHttpException",
            create_not_found_exception,
        )
        .method(
            "protected createAccessDeniedException(\
                 string $message = 'Access Denied.', ?\\Throwable $previous = null): \
                 \\Symfony\\Component\\Security\\Core\\Exception\\AccessDeniedException",
            create_access_denied_exception,
        )
        .method(
            "protected createForm(\
                 string $type, $data = null, array $options = []): \
                 \\Symfony\\Component\\Form\\FormInterface",
            create_form,
        )
        .method(
            "protected createFormBuilder(\
                 $data = null, array $options = []): \
                 \\Symfony\\Component\\Form\\FormBuilderInterface",
            create_form_builder,
        )
        .method("protected getDoctrine()", get_doctrine)
        .method("protected getUser()", get_user)
        .method(
            "protected isCsrfTokenValid(string $id, ?string $token): bool",
            is_csrf_token_valid,
        )
        .method(
            "protected dispatchMessage(\
                 $message, array $stamps = []): \\Symfony\\Component\\Messenger\\Envelope",
            dispatch_message,
        )
        .method(
            "protected addLink(\
                 \\Symfony\\Component\\HttpFoundation\\Request $request, \
                 \\Psr\\Link\\LinkInterface $link)",
            add_link,
        )
}

/// `has()`.
fn has(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    this.get("container")?.call("has", &[id])
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    this.get("container")?.call("get", &[id])
}

/// `generateUrl()`.
fn generate_url(this: &Value, args: &[Value]) -> Outcome {
    let route = &args[0];
    let parameters = &args[1];
    let reference_type = &args[2];
    this.get("container")?
        .call("get", &[&Value::from("router")])?
        .call("generate", &[route, parameters, reference_type])
}

/// `forward()`.
fn forward(this: &Value, args: &[Value]) -> Outcome {
    let controller = &args[0];
    let mut path = args[1].clone();
    let query = &args[2];
    let request = this
        .get("container")?
        .call("get", &[&Value::from("request_stack")])?
        .call("getCurrentRequest", &[])?;
    php::assign(&mut path, &[Some("_controller".into())], controller.clone())?;
    let sub_request = request.call("duplicate", &[query, &Value::Null, &path])?;
    this.get("container")?
        .call("get", &[&Value::from("http_kernel")])?
        .call("handle", &[&sub_request, &Value::from(2)])
}

/// `redirect()`.
fn redirect(_: &Value, args: &[Value]) -> Outcome {
    let url = &args[0];
    let status = &args[1];
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[url, status],
    )
}

/// `redirectToRoute()`.
fn redirect_to_route(this: &Value, args: &[Value]) -> Outcome {
    let route = &args[0];
    let parameters = &args[1];
    let status = &args[2];
    this.call(
        "redirect",
        &[&this.call("generateUrl", &[route, parameters])?, status],
    )
}

/// `json()`.
fn json(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let status = &args[1];
    let headers = &args[2];
    let context = &args[3];
    if this
        .get("container")?
        .call("has", &[&Value::from("serializer")])?
        .is_truthy()
    {
        let json = this
            .get("container")?
            .call("get", &[&Value::from("serializer")])?
            .call(
                "serialize",
                &[
                    data,
                    &Value::from("json"),
                    &php::array_merge(&[
                        &Value::from(php_array!["json_encode_options" => 15]),
                        context,
                    ])?,
                ],
            )?;
        return construct(
            r"Symfony\Component\HttpFoundation\JsonResponse",
            &[&json, status, headers, &Value::from(true)],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\JsonResponse",
        &[data, status, headers],
    )
}

/// `file()`.
fn file(_: &Value, args: &[Value]) -> Outcome {
    let file = &args[0];
    let file_name = &args[1];
    let disposition = &args[2];
    let response = construct(
        r"Symfony\Component\HttpFoundation\BinaryFileResponse",
        &[file],
    )?;
    response.call(
        "setContentDisposition",
        &[
            disposition,
            &if file_name.is_null() {
                response.call("getFile", &[])?.call("getFilename", &[])?
            } else {
                file_name.clone()
            },
        ],
    )?;
    Ok(response)
}

/// `addFlash()`.
fn add_flash(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let message = &args[1];
    let mut session = Value::Null;
    match php::attempt(|| {
        session = this
            .get("container")?
            .call("get", &[&Value::from("request_stack")])?
            .call("getSession", &[])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\HttpFoundation\Exception\SessionNotFoundException"],
            ) =>
        {
            let e = php::caught(thrown);
            return Err(php::exception(
                "LogicException",
                &[
                    &Value::from(
                        "You cannot use the addFlash method if sessions are disabled. Enable them in \
                 \"config/packages/framework.yaml\".",
                    ),
                    &Value::from(0),
                    &e,
                ],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
    if !session.is_a(r"Symfony\Component\HttpFoundation\Session\FlashBagAwareSessionInterface") {
        php::trigger_deprecation(&[
            &Value::from("symfony/framework-bundle"),
            &Value::from("6.2"),
            &Value::from(
                "Calling \"addFlash()\" method when the session does not implement %s is \
                 deprecated.",
            ),
            &Value::from(r"Symfony\Component\HttpFoundation\Session\FlashBagAwareSessionInterface"),
        ])?;
    }
    session
        .call("getFlashBag", &[])?
        .call("add", &[type_, message])?;
    Ok(Value::Null)
}

/// `isGranted()`.
fn is_granted(this: &Value, args: &[Value]) -> Outcome {
    let attributes = &args[0];
    let subject = &args[1];
    if !this
        .get("container")?
        .call("has", &[&Value::from("security.authorization_checker")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "The SecurityBundle is not registered in your application. Try running \
                 \"composer require symfony/security-bundle\".",
            )],
        )?);
    }
    this.get("container")?
        .call("get", &[&Value::from("security.authorization_checker")])?
        .call("isGranted", &[attributes, subject])
}

/// `denyAccessUnlessGranted()`.
fn deny_access_unless_granted(this: &Value, args: &[Value]) -> Outcome {
    let attributes = &args[0];
    let subject = &args[1];
    let message = &args[2];
    if !this.call("isGranted", &[attributes, subject])?.is_truthy() {
        let exception = this.call("createAccessDeniedException", &[message])?;
        exception.call("setAttributes", &[attributes])?;
        exception.call("setSubject", &[subject])?;
        return Err(php::to_thrown(&exception));
    }
    Ok(Value::Null)
}

/// `renderView()`.
fn render_view(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let parameters = &args[1];
    if this
        .get("container")?
        .call("has", &[&Value::from("templating")])?
        .is_truthy()
    {
        php::trigger_error(&[
            &Value::from(
                "Using the \"templating\" service is deprecated since Symfony 4.3 and will be \
                 removed in 5.0; use Twig instead.",
            ),
            &Value::from(16384),
        ])?;
        return this
            .get("container")?
            .call("get", &[&Value::from("templating")])?
            .call("render", &[view, parameters]);
    }
    if !this
        .get("container")?
        .call("has", &[&Value::from("twig")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use the \"renderView\" method if the Templating Component or the \
                 Twig Bundle are not available. Try running \"composer require \
                 symfony/twig-bundle\".",
            )],
        )?);
    }
    this.get("container")?
        .call("get", &[&Value::from("twig")])?
        .call("render", &[view, parameters])
}

/// `render()`.
#[expect(clippy::needless_late_init, reason = "the same steps as in PHP")]
fn render(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let parameters = &args[1];
    let mut response = args[2].clone();
    let response_code = &args[3];
    let content;
    if this
        .get("container")?
        .call("has", &[&Value::from("templating")])?
        .is_truthy()
    {
        php::trigger_error(&[
            &Value::from(
                "Using the \"templating\" service is deprecated since Symfony 4.3 and will be \
                 removed in 5.0; use Twig instead.",
            ),
            &Value::from(16384),
        ])?;
        content = this
            .get("container")?
            .call("get", &[&Value::from("templating")])?
            .call("render", &[view, parameters])?;
    } else if this
        .get("container")?
        .call("has", &[&Value::from("twig")])?
        .is_truthy()
    {
        content = this
            .get("container")?
            .call("get", &[&Value::from("twig")])?
            .call("render", &[view, parameters])?;
    } else {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use the \"render\" method if the Templating Component or the Twig \
                 Bundle are not available. Try running \"composer require \
                 symfony/twig-bundle\".",
            )],
        )?);
    }
    if response.is_null() {
        response = construct(r"Symfony\Component\HttpFoundation\Response", &[])?;
    }
    response.call("setContent", &[&content])?;
    if !response_code.is_null() {
        response.call("setStatusCode", &[response_code])?;
    }
    Ok(response)
}

/// `stream()`.
#[expect(clippy::needless_late_init, reason = "the same steps as in PHP")]
fn stream(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let parameters = &args[1];
    let response = &args[2];
    let callback;
    if this
        .get("container")?
        .call("has", &[&Value::from("templating")])?
        .is_truthy()
    {
        php::trigger_error(&[
            &Value::from(
                "Using the \"templating\" service is deprecated since Symfony 4.3 and will be \
                 removed in 5.0; use Twig instead.",
            ),
            &Value::from(16384),
        ])?;
        let templating = this
            .get("container")?
            .call("get", &[&Value::from("templating")])?;
        callback = {
            let templating = templating.clone();
            let view = view.clone();
            let parameters = parameters.clone();
            php::closure(move |_| {
                templating.call("stream", &[&view, &parameters])?;
                Ok(Value::Null)
            })
        };
    } else if this
        .get("container")?
        .call("has", &[&Value::from("twig")])?
        .is_truthy()
    {
        let twig = this
            .get("container")?
            .call("get", &[&Value::from("twig")])?;
        callback = {
            let twig = twig.clone();
            let view = view.clone();
            let parameters = parameters.clone();
            php::closure(move |_| {
                twig.call("display", &[&view, &parameters])?;
                Ok(Value::Null)
            })
        };
    } else {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use the \"stream\" method if the Templating Component or the Twig \
                 Bundle are not available. Try running \"composer require \
                 symfony/twig-bundle\".",
            )],
        )?);
    }
    if response.is_null() {
        return construct(
            r"Symfony\Component\HttpFoundation\StreamedResponse",
            &[&callback],
        );
    }
    response.call("setCallback", &[&callback])?;
    Ok(response.clone())
}

/// `createNotFoundException()`.
fn create_not_found_exception(_: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous = &args[1];
    construct(
        r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
        &[message, previous],
    )
}

/// `createAccessDeniedException()`.
fn create_access_denied_exception(_: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous = &args[1];
    if !php::class_exists(&[&Value::from(
        r"Symfony\Component\Security\Core\Exception\AccessDeniedException",
    )])?
    .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use the \"createAccessDeniedException\" method if the Security \
                 component is not available. Try running \"composer require \
                 symfony/security-bundle\".",
            )],
        )?);
    }
    construct(
        r"Symfony\Component\Security\Core\Exception\AccessDeniedException",
        &[message, previous],
    )
}

/// `createForm()`.
fn create_form(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let data = &args[1];
    let options = &args[2];
    this.get("container")?
        .call("get", &[&Value::from("form.factory")])?
        .call("create", &[type_, data, options])
}

/// `createFormBuilder()`.
fn create_form_builder(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let options = &args[1];
    this.get("container")?
        .call("get", &[&Value::from("form.factory")])?
        .call(
            "createBuilder",
            &[
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\FormType"),
                data,
                options,
            ],
        )
}

/// `getDoctrine()`.
fn get_doctrine(this: &Value, _: &[Value]) -> Outcome {
    if !this
        .get("container")?
        .call("has", &[&Value::from("doctrine")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "The DoctrineBundle is not registered in your application. Try running \
                 \"composer require symfony/orm-pack\".",
            )],
        )?);
    }
    this.get("container")?
        .call("get", &[&Value::from("doctrine")])
}

/// `getUser()`.
fn get_user(this: &Value, _: &[Value]) -> Outcome {
    if !this
        .get("container")?
        .call("has", &[&Value::from("security.token_storage")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "The SecurityBundle is not registered in your application. Try running \
                 \"composer require symfony/security-bundle\".",
            )],
        )?);
    }
    let token = this
        .get("container")?
        .call("get", &[&Value::from("security.token_storage")])?
        .call("getToken", &[])?;
    if token.is_null() {
        return Ok(Value::Null);
    }
    let user = token.call("getUser", &[])?;
    if !php::is_object(&[&user])?.is_truthy() {
        return Ok(Value::Null);
    }
    Ok(user)
}

/// `isCsrfTokenValid()`.
fn is_csrf_token_valid(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let token = &args[1];
    if !this
        .get("container")?
        .call("has", &[&Value::from("security.csrf.token_manager")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "CSRF protection is not enabled in your application. Enable it with the \
                 \"csrf_protection\" key in \"config/packages/framework.yaml\".",
            )],
        )?);
    }
    this.get("container")?
        .call("get", &[&Value::from("security.csrf.token_manager")])?
        .call(
            "isTokenValid",
            &[&construct(
                r"Symfony\Component\Security\Csrf\CsrfToken",
                &[id, token],
            )?],
        )
}

/// `dispatchMessage()`.
fn dispatch_message(this: &Value, args: &[Value]) -> Outcome {
    let mut message = args[0].clone();
    let stamps = &args[1];
    if !this
        .get("container")?
        .call("has", &[&Value::from("messenger.default_bus")])?
        .is_truthy()
    {
        message = if php::class_exists(&[&Value::from(r"Symfony\Component\Messenger\Envelope")])?
            .is_truthy()
        {
            "You need to define the \"messenger.default_bus\" configuration option.".into()
        } else {
            "Try running \"composer require symfony/messenger\".".into()
        };
        return Err(php::exception(
            "LogicException",
            &[&php::concat(&[
                &Value::from("The message bus is not enabled in your application. "),
                &message,
            ])?],
        )?);
    }
    this.get("container")?
        .call("get", &[&Value::from("messenger.default_bus")])?
        .call("dispatch", &[&message, stamps])
}

/// `addLink()`.
fn add_link(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let link = &args[1];
    if !php::class_exists(&[&Value::from(
        r"Symfony\Component\WebLink\EventListener\AddLinkHeaderListener",
    )])?
    .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use the \"addLink\" method if the WebLink component is not \
                 available. Try running \"composer require symfony/web-link\".",
            )],
        )?);
    }
    let link_provider = request
        .get("attributes")?
        .call("get", &[&Value::from("_links")])?;
    if link_provider.is_null() {
        request.get("attributes")?.call(
            "set",
            &[
                &Value::from("_links"),
                &construct(
                    r"Symfony\Component\WebLink\GenericLinkProvider",
                    &[&Value::from(php_array![link.clone()])],
                )?,
            ],
        )?;
        return Ok(Value::Null);
    }
    request.get("attributes")?.call(
        "set",
        &[
            &Value::from("_links"),
            &link_provider.call("withLink", &[link])?,
        ],
    )?;
    Ok(Value::Null)
}
