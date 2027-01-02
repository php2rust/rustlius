//! `AbstractController`, the base of the controllers that an application has in PHP style.
//!
//! Upstream: symfony/framework-bundle/Controller/AbstractController.php

use php_class::prelude::*;
use symfony_http_foundation::streamed_response::echo;

/// The name of the class.
pub const CLASS: &str = r"Symfony\Bundle\FrameworkBundle\Controller\AbstractController";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one line for each method of PHP")]
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Symfony\Contracts\Service\ServiceSubscriberInterface"])
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Psr\Link\LinkInterface",
            "SplFileInfo",
            r"Symfony\Component\Form\Flow\FormFlowBuilderInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\HttpFoundation\BinaryFileResponse",
            r"Symfony\Component\HttpFoundation\JsonResponse",
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\HttpFoundation\StreamedResponse",
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            r"Symfony\Component\Security\Core\Authorization\AccessDecision",
            r"Symfony\Component\Security\Core\Exception\AccessDeniedException",
            r"Symfony\Component\Security\Core\User\UserInterface",
            "Throwable",
            "UnitEnum",
        ])
        .property("protected ContainerInterface $container")
        .method(
            "setContainer(ContainerInterface $container): ?ContainerInterface",
            set_container,
        )
        .method(
            "static getSubscribedServices(): array",
            get_subscribed_services,
        )
        .method(
            "protected getParameter(string $name): array|bool|string|int|float|UnitEnum|null",
            get_parameter,
        )
        .method(
            "protected generateUrl(\
                 string $route, array $parameters = [], int $referenceType = 1): string",
            generate_url,
        )
        .method(
            "protected forward(string $controller, array $path = [], array $query = []): Response",
            forward,
        )
        .method(
            "protected redirect(string $url, int $status = 302): RedirectResponse",
            redirect,
        )
        .method(
            "protected redirectToRoute(\
                 string $route, array $parameters = [], int $status = 302): RedirectResponse",
            redirect_to_route,
        )
        .method(
            "protected json(\
                 mixed $data, int $status = 200, array $headers = [], array $context = []): \
                 JsonResponse",
            json,
        )
        .method(
            "protected file(\
                 SplFileInfo|string $file, ?string $fileName = null, string $disposition = \
                 'attachment'): BinaryFileResponse",
            file,
        )
        .method(
            "protected addFlash(string $type, mixed $message): void",
            add_flash,
        )
        .method(
            "protected isGranted(mixed $attribute, mixed $subject = null): bool",
            is_granted,
        )
        .method(
            "protected getAccessDecision(mixed $attribute, mixed $subject = null): AccessDecision",
            get_access_decision,
        )
        .method(
            "protected denyAccessUnlessGranted(\
                 mixed $attribute, mixed $subject = null, string $message = 'Access Denied.'): \
                 void",
            deny_access_unless_granted,
        )
        .method(
            "protected renderView(string $view, array $parameters = []): string",
            render_view,
        )
        .method(
            "protected renderBlockView(\
                 string $view, string $block, array $parameters = []): string",
            render_block_view,
        )
        .method(
            "protected render(\
                 string $view, array $parameters = [], ?Response $response = null): Response",
            render,
        )
        .method(
            "protected renderBlock(\
                 string $view, string $block, array $parameters = [], ?Response $response = \
                 null): Response",
            render_block,
        )
        .method(
            "protected stream(\
                 string $view, array $parameters = [], ?StreamedResponse $response = null): \
                 StreamedResponse",
            stream,
        )
        .method(
            "protected createNotFoundException(\
                 string $message = 'Not Found', ?Throwable $previous = null): \
                 NotFoundHttpException",
            create_not_found_exception,
        )
        .method(
            "protected createAccessDeniedException(\
                 string $message = 'Access Denied.', ?Throwable $previous = null): \
                 AccessDeniedException",
            create_access_denied_exception,
        )
        .method(
            "protected createForm(\
                 string $type, mixed $data = null, array $options = []): FormInterface",
            create_form,
        )
        .method(
            "protected createFormBuilder(\
                 mixed $data = null, array $options = []): FormBuilderInterface",
            create_form_builder,
        )
        .method(
            "protected createFormFlowBuilder(\
                 mixed $data = null, array $options = []): FormFlowBuilderInterface",
            create_form_flow_builder,
        )
        .method("protected getUser(): ?UserInterface", get_user)
        .method(
            "protected isCsrfTokenValid(string $id, ?string $token): bool",
            is_csrf_token_valid,
        )
        .method(
            "protected addLink(Request $request, LinkInterface $link): void",
            add_link,
        )
        .method(
            "protected sendEarlyHints(iterable $links = [], ?Response $response = null): Response",
            send_early_hints,
        )
        .method(
            "private doRenderView(\
                 string $view, ?string $block, array $parameters, string $method): string",
            do_render_view,
        )
        .method(
            "private doRender(\
                 string $view, ?string $block, array $parameters, ?Response $response, string \
                 $method): Response",
            do_render,
        )
        .register();
}

/// `setContainer()`.
fn set_container(this: &Value, args: &[Value]) -> Outcome {
    let container = &args[0];
    let previous = this.get("container").unwrap_or_default();
    this.set("container", container.clone())?;
    Ok(previous)
}

/// `getSubscribedServices()`.
fn get_subscribed_services(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["router" => r"?Symfony\Component\Routing\RouterInterface", "request_stack" => r"?Symfony\Component\HttpFoundation\RequestStack", "http_kernel" => r"?Symfony\Component\HttpKernel\HttpKernelInterface", "serializer" => r"?Symfony\Component\Serializer\SerializerInterface", "security.authorization_checker" => r"?Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface", "twig" => r"?Twig\Environment", "form.factory" => r"?Symfony\Component\Form\FormFactoryInterface", "security.token_storage" => r"?Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface", "security.csrf.token_manager" => r"?Symfony\Component\Security\Csrf\CsrfTokenManagerInterface", "parameter_bag" => r"?Symfony\Component\DependencyInjection\ParameterBag\ContainerBagInterface", "web_link.http_header_serializer" => r"?Symfony\Component\WebLink\HttpHeaderSerializer"],
    ))
}

/// `getParameter()`.
fn get_parameter(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this
        .get("container")?
        .call("has", &[&Value::from("parameter_bag")])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\DependencyInjection\Exception\ServiceNotFoundException",
            &[
                &Value::from("parameter_bag."),
                &Value::Null,
                &Value::Null,
                &Value::from(PhpArray::new()),
                &php::sprintf(&[
                    &Value::from(
                        "The \"%s::getParameter()\" method is missing a parameter bag to work \
                 properly. Did you forget to register your controller as a service subscriber? \
                 This can be fixed either by using autoconfiguration or by manually wiring a \
                 \"parameter_bag\" in the service locator passed to the controller.",
                    ),
                    &php::class_of(this),
                ])?,
            ],
        )?);
    }
    this.get("container")?
        .call("get", &[&Value::from("parameter_bag")])?
        .call("get", &[name])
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
    if data.is_null() {
        return construct(
            r"Symfony\Component\HttpFoundation\JsonResponse",
            &[&Value::from("null"), status, headers, &Value::from(true)],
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
            &match file_name.clone() {
                Value::Null => response.call("getFile", &[])?.call("getFilename", &[])?,
                value => value,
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
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from(
                    "You cannot use the addFlash method because class \"%s\" doesn't implement \
                 \"%s\".",
                ),
                &php::get_debug_type(&[&session])?,
                &Value::from(
                    r"Symfony\Component\HttpFoundation\Session\FlashBagAwareSessionInterface",
                ),
            ])?],
        )?);
    }
    session
        .call("getFlashBag", &[])?
        .call("add", &[type_, message])?;
    Ok(Value::Null)
}

/// `isGranted()`.
fn is_granted(this: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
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
        .call("isGranted", &[attribute, subject])
}

/// `getAccessDecision()`.
fn get_access_decision(this: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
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
    let access_decision = construct(
        r"Symfony\Component\Security\Core\Authorization\AccessDecision",
        &[],
    )?;
    access_decision.set(
        "isGranted",
        this.get("container")?
            .call("get", &[&Value::from("security.authorization_checker")])?
            .call("isGranted", &[attribute, subject, &access_decision])?,
    )?;
    Ok(access_decision)
}

/// `denyAccessUnlessGranted()`: the default message gives way to the one of the decision.
fn deny_access_unless_granted(this: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
    let subject = &args[1];
    let message = &args[2];
    let access_decision = this.call("getAccessDecision", &[attribute, subject])?;
    let is_granted = access_decision.get("isGranted")?;
    if !is_granted.is_truthy() {
        let e = this.call(
            "createAccessDeniedException",
            &[
                &if message.text()? == "Access Denied." && access_decision.is_truthy() {
                    access_decision.call("getMessage", &[])?
                } else {
                    message.clone()
                },
            ],
        )?;
        e.call(
            "setAttributes",
            &[&Value::from(php_array![attribute.clone()])],
        )?;
        e.call("setSubject", &[subject])?;
        if access_decision.is_truthy() {
            e.call("setAccessDecision", &[&access_decision])?;
        }
        return Err(php::to_thrown(&e));
    }
    Ok(Value::Null)
}

/// `renderView()`.
fn render_view(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let parameters = &args[1];
    this.call(
        "doRenderView",
        &[view, &Value::Null, parameters, &Value::from("renderView")],
    )
}

/// `renderBlockView()`.
fn render_block_view(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let block = &args[1];
    let parameters = &args[2];
    this.call(
        "doRenderView",
        &[view, block, parameters, &Value::from("renderBlockView")],
    )
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let parameters = &args[1];
    let response = &args[2];
    this.call(
        "doRender",
        &[
            view,
            &Value::Null,
            parameters,
            response,
            &Value::from("render"),
        ],
    )
}

/// `renderBlock()`.
fn render_block(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let block = &args[1];
    let parameters = &args[2];
    let response = &args[3];
    this.call(
        "doRender",
        &[
            view,
            block,
            parameters,
            response,
            &Value::from("renderBlock"),
        ],
    )
}

/// `stream()`.
fn stream(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let parameters = &args[1];
    let response = &args[2];
    if !this
        .get("container")?
        .call("has", &[&Value::from("twig")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You cannot use the \"stream\" method if the Twig Bundle is not available. Try \
                 running \"composer require symfony/twig-bundle\".",
            )],
        )?);
    }
    let twig = this
        .get("container")?
        .call("get", &[&Value::from("twig")])?;
    let callback = {
        let twig = twig.clone();
        let view = view.clone();
        let parameters = parameters.clone();
        php::closure(move |_| {
            // `display()`: the text goes to the output of the response
            let text = twig.call("render", &[&view, &parameters])?;
            echo(text.to_php_string().unwrap_or_default());
            Ok(Value::Null)
        })
    };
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
                "You cannot use the \"createAccessDeniedException\" method if the Security \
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

/// `createFormFlowBuilder()`.
fn create_form_flow_builder(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let options = &args[1];
    this.get("container")?
        .call("get", &[&Value::from("form.factory")])?
        .call(
            "createBuilder",
            &[
                &Value::from(r"Symfony\Component\Form\Flow\Type\FormFlowType"),
                data,
                options,
            ],
        )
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
    token.call("getUser", &[])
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
                "You cannot use the \"addLink\" method if the WebLink component is not \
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

/// `sendEarlyHints()`.
fn send_early_hints(this: &Value, args: &[Value]) -> Outcome {
    let links = &args[0];
    let mut response = args[1].clone();
    if !this
        .get("container")?
        .call("has", &[&Value::from("web_link.http_header_serializer")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You cannot use the \"sendEarlyHints\" method if the WebLink component is not \
                 available. Try running \"composer require symfony/web-link\".",
            )],
        )?);
    }
    if response.is_null() {
        response = construct(r"Symfony\Component\HttpFoundation\Response", &[])?;
    }
    let mut populated_links = Value::from(PhpArray::new());
    for (_, mut link) in links.pairs()? {
        if link.is_a(r"Psr\Link\EvolvableLinkInterface") && !link.call("getRels", &[])?.is_truthy()
        {
            link = link.call("withRel", &[&Value::from("preload")])?;
        }
        php::assign(&mut populated_links, &[None], link.clone())?;
    }
    response.get("headers")?.call(
        "set",
        &[
            &Value::from("Link"),
            &this
                .get("container")?
                .call("get", &[&Value::from("web_link.http_header_serializer")])?
                .call("serialize", &[&populated_links])?,
            &Value::from(false),
        ],
    )?;
    response.call("sendHeaders", &[&Value::from(103)])?;
    Ok(response)
}

/// `doRenderView()`.
fn do_render_view(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let block = &args[1];
    let mut parameters = args[2].clone();
    let method = &args[3];
    if !this
        .get("container")?
        .call("has", &[&Value::from("twig")])?
        .is_truthy()
    {
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from(
                    "You cannot use the \"%s\" method if the Twig Bundle is not available. Try \
                 running \"composer require symfony/twig-bundle\".",
                ),
                method,
            ])?],
        )?);
    }
    for (k, v) in parameters.pairs()? {
        if v.is_a(r"Symfony\Component\Form\FormInterface") {
            php::assign(
                &mut parameters,
                &[Some(k.clone())],
                v.call("createView", &[])?,
            )?;
        }
    }
    if !block.is_null() {
        return this
            .get("container")?
            .call("get", &[&Value::from("twig")])?
            .call("load", &[view])?
            .call("renderBlock", &[block, &parameters]);
    }
    this.get("container")?
        .call("get", &[&Value::from("twig")])?
        .call("render", &[view, &parameters])
}

/// `doRender()`.
fn do_render(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let block = &args[1];
    let parameters = &args[2];
    let mut response = args[3].clone();
    let method = &args[4];
    let content = this.call("doRenderView", &[view, block, parameters, method])?;
    if response.is_null() {
        response = construct(r"Symfony\Component\HttpFoundation\Response", &[])?;
    }
    if same(&Value::from(200), &response.call("getStatusCode", &[])?) {
        for (_, v) in parameters.pairs()? {
            if v.is_a(r"Symfony\Component\Form\FormInterface")
                && v.call("isSubmitted", &[])?.is_truthy()
                && !v.call("isValid", &[])?.is_truthy()
            {
                response.call("setStatusCode", &[&Value::from(422)])?;
                break;
            }
        }
    }
    response.call("setContent", &[&content])?;
    Ok(response)
}
