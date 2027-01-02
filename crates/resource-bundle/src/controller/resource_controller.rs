//! `ResourceController`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ResourceController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\ResourceController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(crate::controller::controller::controller)
        .uses(crate::controller::container_aware::container_aware)
        .uses(crate::controller::bc_layer_request::bc_layer_request)
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .property("protected MetadataInterface $metadata")
        .property("protected RequestConfigurationFactoryInterface $requestConfigurationFactory")
        .property("protected ?ViewHandlerInterface $viewHandler")
        .property("protected RepositoryInterface $repository")
        .property("protected FactoryInterface $factory")
        .property("protected NewResourceFactoryInterface $newResourceFactory")
        .property("protected ObjectManager $manager")
        .property("protected SingleResourceProviderInterface $singleResourceProvider")
        .property("protected ResourcesCollectionProviderInterface $resourcesCollectionProvider")
        .property("protected ResourceFormFactoryInterface $resourceFormFactory")
        .property("protected RedirectHandlerInterface $redirectHandler")
        .property("protected FlashHelperInterface $flashHelper")
        .property("protected AuthorizationCheckerInterface $authorizationChecker")
        .property("protected EventDispatcherInterface $eventDispatcher")
        .property("protected ?StateMachineInterface $stateMachine")
        .property("protected ResourceUpdateHandlerInterface $resourceUpdateHandler")
        .property("protected ResourceDeleteHandlerInterface $resourceDeleteHandler")
        .method(
            "__construct(\
                 MetadataInterface $metadata, RequestConfigurationFactoryInterface \
                 $requestConfigurationFactory, ?ViewHandlerInterface $viewHandler, \
                 RepositoryInterface $repository, FactoryInterface $factory, \
                 NewResourceFactoryInterface $newResourceFactory, ObjectManager $manager, \
                 SingleResourceProviderInterface $singleResourceProvider, \
                 ResourcesCollectionProviderInterface $resourcesFinder, \
                 ResourceFormFactoryInterface $resourceFormFactory, RedirectHandlerInterface \
                 $redirectHandler, FlashHelperInterface $flashHelper, \
                 AuthorizationCheckerInterface $authorizationChecker, EventDispatcherInterface \
                 $eventDispatcher, ?StateMachineInterface $stateMachine, \
                 ResourceUpdateHandlerInterface $resourceUpdateHandler, \
                 ResourceDeleteHandlerInterface $resourceDeleteHandler)",
            constructor,
        )
        .method("showAction(Request $request): Response", show_action)
        .method("indexAction(Request $request): Response", index_action)
        .method("createAction(Request $request): Response", create_action)
        .method("updateAction(Request $request): Response", update_action)
        .method("deleteAction(Request $request): Response", delete_action)
        .method(
            "bulkDeleteAction(Request $request): Response",
            bulk_delete_action,
        )
        .method(
            "applyStateMachineTransitionAction(Request $request): Response",
            apply_state_machine_transition_action,
        )
        .method("protected getParameter(string $name)", get_parameter)
        .method(
            "protected isGrantedOr403(\
                 RequestConfiguration $configuration, string $permission): void",
            is_granted_or403,
        )
        .method(
            "protected findOr404(RequestConfiguration $configuration): ResourceInterface",
            find_or404,
        )
        .method(
            "protected createRestView(\
                 RequestConfiguration $configuration, $data, ?int $statusCode = null): \
                 Response",
            create_rest_view,
        )
        .method(
            "protected getStateMachine(): StateMachineInterface",
            get_state_machine,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let metadata = &args[0];
    let request_configuration_factory = &args[1];
    let view_handler = &args[2];
    let repository = &args[3];
    let factory = &args[4];
    let new_resource_factory = &args[5];
    let manager = &args[6];
    let single_resource_provider = &args[7];
    let resources_finder = &args[8];
    let resource_form_factory = &args[9];
    let redirect_handler = &args[10];
    let flash_helper = &args[11];
    let authorization_checker = &args[12];
    let event_dispatcher = &args[13];
    let state_machine = &args[14];
    let resource_update_handler = &args[15];
    let resource_delete_handler = &args[16];
    this.set("metadata", metadata.clone())?;
    this.set(
        "requestConfigurationFactory",
        request_configuration_factory.clone(),
    )?;
    this.set("viewHandler", view_handler.clone())?;
    this.set("repository", repository.clone())?;
    this.set("factory", factory.clone())?;
    this.set("newResourceFactory", new_resource_factory.clone())?;
    this.set("manager", manager.clone())?;
    this.set("singleResourceProvider", single_resource_provider.clone())?;
    this.set("resourcesCollectionProvider", resources_finder.clone())?;
    this.set("resourceFormFactory", resource_form_factory.clone())?;
    this.set("redirectHandler", redirect_handler.clone())?;
    this.set("flashHelper", flash_helper.clone())?;
    this.set("authorizationChecker", authorization_checker.clone())?;
    this.set("eventDispatcher", event_dispatcher.clone())?;
    this.set("stateMachine", state_machine.clone())?;
    this.set("resourceUpdateHandler", resource_update_handler.clone())?;
    this.set("resourceDeleteHandler", resource_delete_handler.clone())?;
    Ok(Value::Null)
}

/// `showAction()`.
fn show_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("show")])?;
    let resource = this.call("findOr404", &[&configuration])?;
    let event = this.get("eventDispatcher")?.call(
        "dispatch",
        &[&Value::from("show"), &configuration, &resource],
    )?;
    let event_response = event.call("getResponse", &[])?;
    if !event_response.is_null() {
        return Ok(event_response);
    }
    if configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call("render", &[&configuration.call("getTemplate", &[&php::concat(&[&Value::from("show"), &Value::from(".html")])?])?, &Value::from(php_array!["configuration" => configuration.clone(), "metadata" => this.get("metadata")?, "resource" => resource.clone(), php::key(&this.get("metadata")?.call("getName", &[])?)? => resource.clone()])]);
    }
    this.call("createRestView", &[&configuration, &resource])
}

/// `indexAction()`.
fn index_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("index")])?;
    let resources = this
        .get("resourcesCollectionProvider")?
        .call("get", &[&configuration, &this.get("repository")?])?;
    let event = this.get("eventDispatcher")?.call(
        "dispatchMultiple",
        &[&Value::from("index"), &configuration, &resources],
    )?;
    let event_response = event.call("getResponse", &[])?;
    if !event_response.is_null() {
        return Ok(event_response);
    }
    if configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call("render", &[&configuration.call("getTemplate", &[&php::concat(&[&Value::from("index"), &Value::from(".html")])?])?, &Value::from(php_array!["configuration" => configuration.clone(), "metadata" => this.get("metadata")?, "resources" => resources.clone(), php::key(&this.get("metadata")?.call("getPluralName", &[])?)? => resources.clone()])]);
    }
    this.call("createRestView", &[&configuration, &resources])
}

/// `createAction()`.
fn create_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut response_code = Value::Null;
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("create")])?;
    let mut new_resource = this
        .get("newResourceFactory")?
        .call("create", &[&configuration, &this.get("factory")?])?;
    let form = this
        .get("resourceFormFactory")?
        .call("create", &[&configuration, &new_resource])?;
    form.call("handleRequest", &[request])?;
    if request
        .call("isMethod", &[&Value::from("POST")])?
        .is_truthy()
        && form.call("isSubmitted", &[])?.is_truthy()
        && form.call("isValid", &[])?.is_truthy()
    {
        new_resource = form.call("getData", &[])?;
        let event = this.get("eventDispatcher")?.call(
            "dispatchPreEvent",
            &[&Value::from("create"), &configuration, &new_resource],
        )?;
        if event.call("isStopped", &[])?.is_truthy()
            && !configuration.call("isHtmlRequest", &[])?.is_truthy()
        {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\HttpException",
                &[
                    &event.call("getErrorCode", &[])?,
                    &event.call("getMessage", &[])?,
                ],
            )?);
        }
        if event.call("isStopped", &[])?.is_truthy() {
            this.get("flashHelper")?
                .call("addFlashFromEvent", &[&configuration, &event])?;
            let event_response = event.call("getResponse", &[])?;
            if !event_response.is_null() {
                return Ok(event_response);
            }
            return this
                .get("redirectHandler")?
                .call("redirectToIndex", &[&configuration, &new_resource]);
        }
        if configuration.call("hasStateMachine", &[])?.is_truthy() {
            let state_machine = this.call("getStateMachine", &[])?;
            state_machine.call("apply", &[&configuration, &new_resource])?;
        }
        this.get("repository")?.call("add", &[&new_resource])?;
        if configuration.call("isHtmlRequest", &[])?.is_truthy() {
            this.get("flashHelper")?.call(
                "addSuccessFlash",
                &[&configuration, &Value::from("create"), &new_resource],
            )?;
        }
        let post_event = this.get("eventDispatcher")?.call(
            "dispatchPostEvent",
            &[&Value::from("create"), &configuration, &new_resource],
        )?;
        if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
            return this.call(
                "createRestView",
                &[&configuration, &new_resource, &Value::from(201)],
            );
        }
        let post_event_response = post_event.call("getResponse", &[])?;
        if !post_event_response.is_null() {
            return Ok(post_event_response);
        }
        return this
            .get("redirectHandler")?
            .call("redirectToResource", &[&configuration, &new_resource]);
    }
    if request
        .call("isMethod", &[&Value::from("POST")])?
        .is_truthy()
        && form.call("isSubmitted", &[])?.is_truthy()
        && !form.call("isValid", &[])?.is_truthy()
    {
        response_code = Value::from(422);
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &form, &Value::from(400)],
        );
    }
    let initialize_event = this.get("eventDispatcher")?.call(
        "dispatchInitializeEvent",
        &[&Value::from("create"), &configuration, &new_resource],
    )?;
    let initialize_event_response = initialize_event.call("getResponse", &[])?;
    if !initialize_event_response.is_null() {
        return Ok(initialize_event_response);
    }
    this.call("render", &[&configuration.call("getTemplate", &[&php::concat(&[&Value::from("create"), &Value::from(".html")])?])?, &Value::from(php_array!["configuration" => configuration.clone(), "metadata" => this.get("metadata")?, "resource" => new_resource.clone(), php::key(&this.get("metadata")?.call("getName", &[])?)? => new_resource.clone(), "form" => form.call("createView", &[])?]), &Value::Null, &match response_code.clone() { Value::Null => Value::from(200), value => value }])
}

/// `updateAction()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn update_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut response_code = Value::Null;
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("update")])?;
    let mut resource = this.call("findOr404", &[&configuration])?;
    let form = this
        .get("resourceFormFactory")?
        .call("create", &[&configuration, &resource])?;
    form.call("handleRequest", &[request])?;
    if php::in_array(&[
        &request.call("getMethod", &[])?,
        &Value::from(php_array!["POST", "PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
        && form.call("isSubmitted", &[])?.is_truthy()
        && form.call("isValid", &[])?.is_truthy()
    {
        resource = form.call("getData", &[])?;
        let event = this.get("eventDispatcher")?.call(
            "dispatchPreEvent",
            &[&Value::from("update"), &configuration, &resource],
        )?;
        if event.call("isStopped", &[])?.is_truthy()
            && !configuration.call("isHtmlRequest", &[])?.is_truthy()
        {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\HttpException",
                &[
                    &event.call("getErrorCode", &[])?,
                    &event.call("getMessage", &[])?,
                ],
            )?);
        }
        if event.call("isStopped", &[])?.is_truthy() {
            this.get("flashHelper")?
                .call("addFlashFromEvent", &[&configuration, &event])?;
            let event_response = event.call("getResponse", &[])?;
            if !event_response.is_null() {
                return Ok(event_response);
            }
            return this
                .get("redirectHandler")?
                .call("redirectToResource", &[&configuration, &resource]);
        }
        match php::attempt(|| {
            this.get("resourceUpdateHandler")?.call(
                "handle",
                &[&resource, &configuration, &this.get("manager")?],
            )?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Resource\Exception\UpdateHandlingException"],
                ) =>
            {
                let exception = php::caught(thrown);
                if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
                    return this.call(
                        "createRestView",
                        &[
                            &configuration,
                            &form,
                            &exception.call("getApiResponseCode", &[])?,
                        ],
                    );
                }
                this.get("flashHelper")?.call(
                    "addErrorFlash",
                    &[&configuration, &exception.call("getFlash", &[])?],
                )?;
                return this
                    .get("redirectHandler")?
                    .call("redirectToReferer", &[&configuration]);
            }
            Err(thrown) => return Err(thrown),
        }
        if configuration.call("isHtmlRequest", &[])?.is_truthy() {
            this.get("flashHelper")?.call(
                "addSuccessFlash",
                &[&configuration, &Value::from("update"), &resource],
            )?;
        }
        let post_event = this.get("eventDispatcher")?.call(
            "dispatchPostEvent",
            &[&Value::from("update"), &configuration, &resource],
        )?;
        if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
            if configuration
                .call("getParameters", &[])?
                .call(
                    "get",
                    &[&Value::from("return_content"), &Value::from(false)],
                )?
                .is_truthy()
            {
                return this.call(
                    "createRestView",
                    &[&configuration, &resource, &Value::from(200)],
                );
            }
            return this.call(
                "createRestView",
                &[&configuration, &Value::Null, &Value::from(204)],
            );
        }
        let post_event_response = post_event.call("getResponse", &[])?;
        if !post_event_response.is_null() {
            return Ok(post_event_response);
        }
        return this
            .get("redirectHandler")?
            .call("redirectToResource", &[&configuration, &resource]);
    }
    if php::in_array(&[
        &request.call("getMethod", &[])?,
        &Value::from(php_array!["POST", "PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
        && form.call("isSubmitted", &[])?.is_truthy()
        && !form.call("isValid", &[])?.is_truthy()
    {
        response_code = Value::from(422);
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &form, &Value::from(400)],
        );
    }
    let initialize_event = this.get("eventDispatcher")?.call(
        "dispatchInitializeEvent",
        &[&Value::from("update"), &configuration, &resource],
    )?;
    let initialize_event_response = initialize_event.call("getResponse", &[])?;
    if !initialize_event_response.is_null() {
        return Ok(initialize_event_response);
    }
    this.call("render", &[&configuration.call("getTemplate", &[&php::concat(&[&Value::from("update"), &Value::from(".html")])?])?, &Value::from(php_array!["configuration" => configuration.clone(), "metadata" => this.get("metadata")?, "resource" => resource.clone(), php::key(&this.get("metadata")?.call("getName", &[])?)? => resource.clone(), "form" => form.call("createView", &[])?]), &Value::Null, &match response_code.clone() { Value::Null => Value::from(200), value => value }])
}

/// `deleteAction()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn delete_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("delete")])?;
    let resource = this.call("findOr404", &[&configuration])?;
    if configuration
        .call("isCsrfProtectionEnabled", &[])?
        .is_truthy()
        && !this
            .call(
                "isCsrfTokenValid",
                &[
                    &php::strval(&resource.call("getId", &[])?)?,
                    &php::strval(
                        &request
                            .get("request")?
                            .call("get", &[&Value::from("_csrf_token")])?,
                    )?,
                ],
            )?
            .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[&Value::from(403), &Value::from("Invalid csrf token.")],
        )?);
    }
    let event = this.get("eventDispatcher")?.call(
        "dispatchPreEvent",
        &[&Value::from("delete"), &configuration, &resource],
    )?;
    if event.call("isStopped", &[])?.is_truthy()
        && !configuration.call("isHtmlRequest", &[])?.is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[
                &event.call("getErrorCode", &[])?,
                &event.call("getMessage", &[])?,
            ],
        )?);
    }
    if event.call("isStopped", &[])?.is_truthy() {
        this.get("flashHelper")?
            .call("addFlashFromEvent", &[&configuration, &event])?;
        let event_response = event.call("getResponse", &[])?;
        if !event_response.is_null() {
            return Ok(event_response);
        }
        return this
            .get("redirectHandler")?
            .call("redirectToIndex", &[&configuration, &resource]);
    }
    match php::attempt(|| {
        this.get("resourceDeleteHandler")?
            .call("handle", &[&resource, &this.get("repository")?])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Resource\Exception\DeleteHandlingException"],
            ) =>
        {
            let exception = php::caught(thrown);
            if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
                return this.call(
                    "createRestView",
                    &[
                        &configuration,
                        &Value::Null,
                        &exception.call("getApiResponseCode", &[])?,
                    ],
                );
            }
            this.get("flashHelper")?.call(
                "addErrorFlash",
                &[&configuration, &exception.call("getFlash", &[])?],
            )?;
            return this
                .get("redirectHandler")?
                .call("redirectToReferer", &[&configuration]);
        }
        Err(thrown) => return Err(thrown),
    }
    if configuration.call("isHtmlRequest", &[])?.is_truthy() {
        this.get("flashHelper")?.call(
            "addSuccessFlash",
            &[&configuration, &Value::from("delete"), &resource],
        )?;
    }
    let post_event = this.get("eventDispatcher")?.call(
        "dispatchPostEvent",
        &[&Value::from("delete"), &configuration, &resource],
    )?;
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &Value::Null, &Value::from(204)],
        );
    }
    let post_event_response = post_event.call("getResponse", &[])?;
    if !post_event_response.is_null() {
        return Ok(post_event_response);
    }
    this.get("redirectHandler")?
        .call("redirectToIndex", &[&configuration, &resource])
}

/// `bulkDeleteAction()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn bulk_delete_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut post_event = Value::Null;
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call(
        "isGrantedOr403",
        &[&configuration, &Value::from("bulk_delete")],
    )?;
    let resources = this
        .get("resourcesCollectionProvider")?
        .call("get", &[&configuration, &this.get("repository")?])?;
    if configuration
        .call("isCsrfProtectionEnabled", &[])?
        .is_truthy()
        && !this
            .call(
                "isCsrfTokenValid",
                &[
                    &Value::from("bulk_delete"),
                    &php::strval(
                        &request
                            .get("request")?
                            .call("get", &[&Value::from("_csrf_token")])?,
                    )?,
                ],
            )?
            .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[&Value::from(403), &Value::from("Invalid csrf token.")],
        )?);
    }
    this.get("eventDispatcher")?.call(
        "dispatchMultiple",
        &[&Value::from("bulk_delete"), &configuration, &resources],
    )?;
    for (_, resource) in resources.pairs()? {
        let event = this.get("eventDispatcher")?.call(
            "dispatchPreEvent",
            &[&Value::from("delete"), &configuration, &resource],
        )?;
        if event.call("isStopped", &[])?.is_truthy()
            && !configuration.call("isHtmlRequest", &[])?.is_truthy()
        {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\HttpException",
                &[
                    &event.call("getErrorCode", &[])?,
                    &event.call("getMessage", &[])?,
                ],
            )?);
        }
        if event.call("isStopped", &[])?.is_truthy() {
            this.get("flashHelper")?
                .call("addFlashFromEvent", &[&configuration, &event])?;
            let event_response = event.call("getResponse", &[])?;
            if !event_response.is_null() {
                return Ok(event_response);
            }
            return this
                .get("redirectHandler")?
                .call("redirectToIndex", &[&configuration, &resource]);
        }
        match php::attempt(|| {
            this.get("resourceDeleteHandler")?
                .call("handle", &[&resource, &this.get("repository")?])?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Resource\Exception\DeleteHandlingException"],
                ) =>
            {
                let exception = php::caught(thrown);
                if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
                    return this.call(
                        "createRestView",
                        &[
                            &configuration,
                            &Value::Null,
                            &exception.call("getApiResponseCode", &[])?,
                        ],
                    );
                }
                this.get("flashHelper")?.call(
                    "addErrorFlash",
                    &[&configuration, &exception.call("getFlash", &[])?],
                )?;
                return this
                    .get("redirectHandler")?
                    .call("redirectToReferer", &[&configuration]);
            }
            Err(thrown) => return Err(thrown),
        }
        post_event = this.get("eventDispatcher")?.call(
            "dispatchPostEvent",
            &[&Value::from("delete"), &configuration, &resource],
        )?;
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &Value::Null, &Value::from(204)],
        );
    }
    this.get("flashHelper")?.call(
        "addSuccessFlash",
        &[&configuration, &Value::from("bulk_delete")],
    )?;
    if !post_event.is_null() {
        let post_event_response = post_event.call("getResponse", &[])?;
        if !post_event_response.is_null() {
            return Ok(post_event_response);
        }
    }
    this.get("redirectHandler")?
        .call("redirectToIndex", &[&configuration])
}

/// `applyStateMachineTransitionAction()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn apply_state_machine_transition_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let state_machine = this.call("getStateMachine", &[])?;
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("update")])?;
    let resource = this.call("findOr404", &[&configuration])?;
    if configuration
        .call("isCsrfProtectionEnabled", &[])?
        .is_truthy()
        && !this
            .call(
                "isCsrfTokenValid",
                &[
                    &php::strval(&resource.call("getId", &[])?)?,
                    &this.call("getFromRequest", &[request, &Value::from("_csrf_token")])?,
                ],
            )?
            .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[&Value::from(403), &Value::from("Invalid CSRF token.")],
        )?);
    }
    let event = this.get("eventDispatcher")?.call(
        "dispatchPreEvent",
        &[&Value::from("update"), &configuration, &resource],
    )?;
    if event.call("isStopped", &[])?.is_truthy()
        && !configuration.call("isHtmlRequest", &[])?.is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[
                &event.call("getErrorCode", &[])?,
                &event.call("getMessage", &[])?,
            ],
        )?);
    }
    if event.call("isStopped", &[])?.is_truthy() {
        this.get("flashHelper")?
            .call("addFlashFromEvent", &[&configuration, &event])?;
        let event_response = event.call("getResponse", &[])?;
        if !event_response.is_null() {
            return Ok(event_response);
        }
        return this
            .get("redirectHandler")?
            .call("redirectToResource", &[&configuration, &resource]);
    }
    if !state_machine
        .call("can", &[&configuration, &resource])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
            &[],
        )?);
    }
    match php::attempt(|| {
        this.get("resourceUpdateHandler")?.call(
            "handle",
            &[&resource, &configuration, &this.get("manager")?],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Resource\Exception\UpdateHandlingException"],
            ) =>
        {
            let exception = php::caught(thrown);
            if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
                return this.call(
                    "createRestView",
                    &[
                        &configuration,
                        &resource,
                        &exception.call("getApiResponseCode", &[])?,
                    ],
                );
            }
            this.get("flashHelper")?.call(
                "addErrorFlash",
                &[&configuration, &exception.call("getFlash", &[])?],
            )?;
            return this
                .get("redirectHandler")?
                .call("redirectToReferer", &[&configuration]);
        }
        Err(thrown) => return Err(thrown),
    }
    if configuration.call("isHtmlRequest", &[])?.is_truthy() {
        this.get("flashHelper")?.call(
            "addSuccessFlash",
            &[&configuration, &Value::from("update"), &resource],
        )?;
    }
    let post_event = this.get("eventDispatcher")?.call(
        "dispatchPostEvent",
        &[&Value::from("update"), &configuration, &resource],
    )?;
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        if configuration
            .call("getParameters", &[])?
            .call("get", &[&Value::from("return_content"), &Value::from(true)])?
            .is_truthy()
        {
            return this.call(
                "createRestView",
                &[&configuration, &resource, &Value::from(200)],
            );
        }
        return this.call(
            "createRestView",
            &[&configuration, &Value::Null, &Value::from(204)],
        );
    }
    let post_event_response = post_event.call("getResponse", &[])?;
    if !post_event_response.is_null() {
        return Ok(post_event_response);
    }
    this.get("redirectHandler")?
        .call("redirectToResource", &[&configuration, &resource])
}

/// `getParameter()`.
fn get_parameter(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this
        .get("container")?
        .is_a(r"Symfony\Component\DependencyInjection\ContainerInterface")
    {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Container passed to \"%s\" has to implements \"%s\"."),
                &Value::from(r"Sylius\Bundle\ResourceBundle\Controller\ResourceController"),
                &Value::from(r"Symfony\Component\DependencyInjection\ContainerInterface"),
            ])?],
        )?);
    }
    this.get("container")?.call("getParameter", &[name])
}

/// `isGrantedOr403()`.
fn is_granted_or403(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let mut permission = args[1].clone();
    if !configuration.call("hasPermission", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    permission = configuration.call("getPermission", &[&permission])?;
    if !this
        .get("authorizationChecker")?
        .call("isGranted", &[configuration, &permission])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\Security\Core\Exception\AccessDeniedException",
            &[],
        )?);
    }
    Ok(Value::Null)
}

/// `findOr404()`.
fn find_or404(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let resource = this
        .get("singleResourceProvider")?
        .call("get", &[configuration, &this.get("repository")?])?;
    if resource.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&php::sprintf(&[
                &Value::from("The \"%s\" has not been found"),
                &this.get("metadata")?.call("getHumanizedName", &[])?,
            ])?],
        )?);
    }
    Ok(resource)
}

/// `createRestView()`.
fn create_rest_view(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let data = &args[1];
    let status_code = &args[2];
    if !php::class_exists(&[&Value::from(r"FOS\RestBundle\View\View")])?.is_truthy()
        || this.get("viewHandler")?.is_null()
    {
        return Err(php::exception(
            r"Sylius\Resource\Exception\LogicException",
            &[&Value::from(
                "You can not use the \"non-html\" request if FriendsOfSymfony Rest Bundle is \
                 not available. Try running \"composer require friendsofsymfony/rest-bundle\".",
            )],
        )?);
    }
    let view = call_static(r"FOS\RestBundle\View\View", "create", &[data, status_code])?;
    this.get("viewHandler")?
        .call("handle", &[configuration, &view])
}

/// `getStateMachine()`.
fn get_state_machine(this: &Value, _: &[Value]) -> Outcome {
    if this.get("stateMachine")?.is_null() {
        return Err(php::exception(
            r"Sylius\Resource\Exception\LogicException",
            &[&Value::from(
                "You can not use the \"state-machine\" if Winzou State Machine Bundle is not \
                 available. Try running \"composer require winzou/state-machine-bundle\".",
            )],
        )?);
    }
    this.get("stateMachine")
}
