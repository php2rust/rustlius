//! `UserController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Controller/UserController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Controller\UserController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Controller\ResourceController")
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration",
            r"Sylius\Component\User\Model\UserInterface",
            r"Sylius\Component\User\Security\Generator\GeneratorInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method(
            "changePasswordAction(Request $request): Response",
            change_password_action,
        )
        .method(
            "requestPasswordResetTokenAction(Request $request): Response",
            request_password_reset_token_action,
        )
        .method(
            "resetPasswordAction(Request $request, string $token): Response",
            reset_password_action,
        )
        .method(
            "verifyAction(Request $request, string $token): Response",
            verify_action,
        )
        .method(
            "requestVerificationTokenAction(Request $request): Response",
            request_verification_token_action,
        )
        .method(
            "protected prepareResetPasswordRequest(\
                 Request $request, GeneratorInterface $generator, string $senderEvent): \
                 Response",
            prepare_reset_password_request,
        )
        .method(
            "protected addTranslatedFlash(string $type, string $message): void",
            add_translated_flash,
        )
        .method(
            "protected createResourceForm(\
                 RequestConfiguration $configuration, string $type, mixed $object): \
                 FormInterface",
            create_resource_form,
        )
        .method(
            "protected handleExpiredToken(\
                 Request $request, RequestConfiguration $configuration, UserInterface $user): \
                 Response",
            handle_expired_token,
        )
        .method(
            "protected handleResetPasswordRequest(\
                 GeneratorInterface $generator, UserInterface $user, string $senderEvent): \
                 void",
            handle_reset_password_request,
        )
        .method(
            "protected handleResetPassword(\
                 Request $request, RequestConfiguration $configuration, UserInterface $user, \
                 string $newPassword): Response",
            handle_reset_password,
        )
        .method(
            "protected handleChangePassword(\
                 Request $request, RequestConfiguration $configuration, UserInterface $user, \
                 string $newPassword): Response",
            handle_change_password,
        )
        .method("protected getUser(): ?UserInterface", get_user)
        .method(
            "private getSyliusAttribute(\
                 Request $request, string $attribute, mixed $default = null): mixed",
            get_sylius_attribute,
        )
        .register();
}

/// `changePasswordAction()`.
fn change_password_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    if !this
        .get("container")?
        .call("get", &[&Value::from("security.authorization_checker")])?
        .call("isGranted", &[&Value::from("IS_AUTHENTICATED_REMEMBERED")])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\Security\Core\Exception\AccessDeniedException",
            &[&Value::from(
                "You have to be registered user to access this section.",
            )],
        )?);
    }
    let user = this
        .get("container")?
        .call("get", &[&Value::from("security.token_storage")])?
        .call("getToken", &[])?
        .call("getUser", &[])?;
    let change_password = construct(r"Sylius\Bundle\UserBundle\Form\Model\ChangePassword", &[])?;
    let form_type = this.call(
        "getSyliusAttribute",
        &[
            request,
            &Value::from("form"),
            &Value::from(r"Sylius\Bundle\UserBundle\Form\Type\UserChangePasswordType"),
        ],
    )?;
    let form = this.call(
        "createResourceForm",
        &[&configuration, &form_type, &change_password],
    )?;
    if php::in_array(&[
        &request.call("getMethod", &[])?,
        &Value::from(php_array!["POST", "PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
        && form
            .call("handleRequest", &[request])?
            .call("isSubmitted", &[])?
            .is_truthy()
        && form.call("isValid", &[])?.is_truthy()
    {
        return this.call(
            "handleChangePassword",
            &[
                request,
                &configuration,
                &user,
                &change_password.call("getNewPassword", &[])?,
            ],
        );
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &form, &Value::from(400)],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&this
            .get("container")?
            .call("get", &[&Value::from("twig")])?
            .call(
                "render",
                &[
                    &configuration.call("getTemplate", &[&Value::from("changePassword.html")])?,
                    &Value::from(php_array!["form" => form.call("createView", &[])?]),
                ],
            )?],
    )
}

/// `requestPasswordResetTokenAction()`.
fn request_password_reset_token_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let generator = this.get("container")?.call(
        "get",
        &[&php::sprintf(&[
            &Value::from("sylius.%s.token_generator.password_reset"),
            &this.get("metadata")?.call("getName", &[])?,
        ])?],
    )?;
    this.call(
        "prepareResetPasswordRequest",
        &[
            request,
            &generator,
            &Value::from("sylius.user.password_reset.request.token"),
        ],
    )
}

/// `resetPasswordAction()`.
fn reset_password_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let token = &args[1];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    let user = this.get("repository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["passwordResetToken" => token.clone()],
        )],
    )?;
    if user.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&Value::from("Token not found.")],
        )?);
    }
    let resetting = this
        .get("metadata")?
        .call("getParameter", &[&Value::from("resetting")])?;
    let lifetime = construct(
        "DateInterval",
        &[&resetting
            .item(&Value::from("token"))?
            .item(&Value::from("ttl"))?],
    )?;
    if !user
        .call("isPasswordRequestNonExpired", &[&lifetime])?
        .is_truthy()
    {
        return this.call("handleExpiredToken", &[request, &configuration, &user]);
    }
    let password_reset = construct(r"Sylius\Bundle\UserBundle\Form\Model\PasswordReset", &[])?;
    let form_type = this.call(
        "getSyliusAttribute",
        &[
            request,
            &Value::from("form"),
            &Value::from(r"Sylius\Bundle\UserBundle\Form\Type\UserResetPasswordType"),
        ],
    )?;
    let form = this.call(
        "createResourceForm",
        &[&configuration, &form_type, &password_reset],
    )?;
    if php::in_array(&[
        &request.call("getMethod", &[])?,
        &Value::from(php_array!["POST", "PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
        && form
            .call("handleRequest", &[request])?
            .call("isSubmitted", &[])?
            .is_truthy()
        && form.call("isValid", &[])?.is_truthy()
    {
        return this.call(
            "handleResetPassword",
            &[
                request,
                &configuration,
                &user,
                &password_reset.call("getPassword", &[])?,
            ],
        );
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &form, &Value::from(400)],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&this
            .get("container")?
            .call("get", &[&Value::from("twig")])?
            .call(
                "render",
                &[
                    &configuration.call("getTemplate", &[&Value::from("resetPassword.html")])?,
                    &Value::from(
                        php_array!["form" => form.call("createView", &[])?, "user" => user.clone()],
                    ),
                ],
            )?],
    )
}

/// `verifyAction()`.
fn verify_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let token = &args[1];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    let redirect_route = this.call(
        "getSyliusAttribute",
        &[request, &Value::from("redirect"), &Value::Null],
    )?;
    let response = this.call("redirectToRoute", &[&redirect_route])?;
    let user = this.get("repository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["emailVerificationToken" => token.clone()],
        )],
    )?;
    if user.is_null() {
        if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
            return this.call(
                "createRestView",
                &[&configuration, &configuration, &Value::from(400)],
            );
        }
        this.call(
            "addTranslatedFlash",
            &[
                &Value::from("error"),
                &Value::from("sylius.user.verify_email_by_invalid_token"),
            ],
        )?;
        return this.call("redirectToRoute", &[&redirect_route]);
    }
    user.call("setVerifiedAt", &[&construct("DateTime", &[])?])?;
    user.call("setEmailVerificationToken", &[&Value::Null])?;
    user.call("enable", &[])?;
    let event_dispatcher = this
        .get("container")?
        .call("get", &[&Value::from("event_dispatcher")])?;
    event_dispatcher.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[&user])?,
            &Value::from("sylius.user.pre_email_verification"),
        ],
    )?;
    this.get("manager")?.call("flush", &[])?;
    event_dispatcher.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[&user])?,
            &Value::from("sylius.user.post_email_verification"),
        ],
    )?;
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call("createRestView", &[&configuration, &user]);
    }
    let flash_message = this.call(
        "getSyliusAttribute",
        &[
            request,
            &Value::from("flash"),
            &Value::from("sylius.user.verify_email"),
        ],
    )?;
    this.call(
        "addTranslatedFlash",
        &[&Value::from("success"), &flash_message],
    )?;
    Ok(response)
}

/// `requestVerificationTokenAction()`.
fn request_verification_token_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    let redirect_route = this.call(
        "getSyliusAttribute",
        &[request, &Value::from("redirect"), &Value::from("referer")],
    )?;
    let user = this.call("getUser", &[])?;
    if user.is_null() {
        if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
            return this.call(
                "createRestView",
                &[&configuration, &configuration, &Value::from(401)],
            );
        }
        this.call(
            "addTranslatedFlash",
            &[
                &Value::from("notice"),
                &Value::from("sylius.user.verify_no_user"),
            ],
        )?;
        return this
            .get("redirectHandler")?
            .call("redirectToRoute", &[&configuration, &redirect_route]);
    }
    if !user.call("getVerifiedAt", &[])?.is_null() {
        if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
            return this.call(
                "createRestView",
                &[&configuration, &configuration, &Value::from(400)],
            );
        }
        this.call(
            "addTranslatedFlash",
            &[
                &Value::from("notice"),
                &Value::from("sylius.user.verify_verified_email"),
            ],
        )?;
        return this
            .get("redirectHandler")?
            .call("redirectToRoute", &[&configuration, &redirect_route]);
    }
    let token_generator = this.get("container")?.call(
        "get",
        &[&php::sprintf(&[
            &Value::from("sylius.%s.token_generator.email_verification"),
            &this.get("metadata")?.call("getName", &[])?,
        ])?],
    )?;
    user.call(
        "setEmailVerificationToken",
        &[&token_generator.call("generate", &[])?],
    )?;
    this.get("manager")?.call("flush", &[])?;
    let event_dispatcher = this
        .get("container")?
        .call("get", &[&Value::from("event_dispatcher")])?;
    event_dispatcher.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[&user])?,
            &Value::from("sylius.user.email_verification.token"),
        ],
    )?;
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &Value::Null, &Value::from(204)],
        );
    }
    this.call(
        "addTranslatedFlash",
        &[
            &Value::from("success"),
            &Value::from("sylius.user.verify_email_request"),
        ],
    )?;
    this.get("redirectHandler")?
        .call("redirectToRoute", &[&configuration, &redirect_route])
}

/// `prepareResetPasswordRequest()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn prepare_reset_password_request(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let generator = &args[1];
    let sender_event = &args[2];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    let password_reset = construct(
        r"Sylius\Bundle\UserBundle\Form\Model\PasswordResetRequest",
        &[],
    )?;
    let form_type = this.call(
        "getSyliusAttribute",
        &[
            request,
            &Value::from("form"),
            &Value::from(r"Sylius\Bundle\UserBundle\Form\Type\UserRequestPasswordResetType"),
        ],
    )?;
    let form = this.call(
        "createResourceForm",
        &[&configuration, &form_type, &password_reset],
    )?;
    let template = this.call(
        "getSyliusAttribute",
        &[request, &Value::from("template"), &Value::Null],
    )?;
    if configuration.call("isHtmlRequest", &[])?.is_truthy() {
        assert::not_null(&[&template, &Value::from("Template is not configured.")])?;
    }
    if php::in_array(&[
        &request.call("getMethod", &[])?,
        &Value::from(php_array!["POST", "PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
        && form
            .call("handleRequest", &[request])?
            .call("isSubmitted", &[])?
            .is_truthy()
        && form.call("isValid", &[])?.is_truthy()
    {
        let user_repository = this.get("repository")?;
        assert::is_instance_of(&[
            &user_repository,
            &Value::from(r"Sylius\Component\User\Repository\UserRepositoryInterface"),
        ])?;
        let user =
            user_repository.call("findOneByEmail", &[&password_reset.call("getEmail", &[])?])?;
        if !user.is_null() && user.call("isEnabled", &[])?.is_truthy() {
            this.call(
                "handleResetPasswordRequest",
                &[generator, &user, sender_event],
            )?;
        }
        if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
            this.call(
                "createRestView",
                &[&configuration, &Value::Null, &Value::from(204)],
            )?;
        }
        this.call(
            "addTranslatedFlash",
            &[
                &Value::from("success"),
                &Value::from("sylius.user.reset_password_request"),
            ],
        )?;
        let redirect_route = this.call(
            "getSyliusAttribute",
            &[request, &Value::from("redirect"), &Value::Null],
        )?;
        assert::not_null(&[&redirect_route, &Value::from("Redirect is not configured.")])?;
        if php::is_array(&[&redirect_route])?.is_truthy() {
            return this.get("redirectHandler")?.call(
                "redirectToRoute",
                &[
                    &configuration,
                    &configuration
                        .call("getParameters", &[])?
                        .call("get", &[&Value::from("redirect")])?
                        .item(&Value::from("route"))?,
                    &configuration
                        .call("getParameters", &[])?
                        .call("get", &[&Value::from("redirect")])?
                        .item(&Value::from("parameters"))?,
                ],
            );
        }
        return this
            .get("redirectHandler")?
            .call("redirectToRoute", &[&configuration, &redirect_route]);
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[&configuration, &form, &Value::from(400)],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&this
            .get("container")?
            .call("get", &[&Value::from("twig")])?
            .call(
                "render",
                &[
                    &template,
                    &Value::from(php_array!["form" => form.call("createView", &[])?]),
                ],
            )?],
    )
}

/// `addTranslatedFlash()`.
fn add_translated_flash(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let message = &args[1];
    let translator = this
        .get("container")?
        .call("get", &[&Value::from("translator")])?;
    this.get("container")?
        .call("get", &[&Value::from("request_stack")])?
        .call("getSession", &[])?
        .call("getFlashBag", &[])?
        .call(
            "add",
            &[
                type_,
                &translator.call(
                    "trans",
                    &[
                        message,
                        &Value::from(PhpArray::new()),
                        &Value::from("flashes"),
                    ],
                )?,
            ],
        )?;
    Ok(Value::Null)
}

/// `createResourceForm()`.
fn create_resource_form(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let type_ = &args[1];
    let object = &args[2];
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this
            .get("container")?
            .call("get", &[&Value::from("form.factory")])?
            .call(
                "createNamed",
                &[
                    &Value::from(""),
                    type_,
                    object,
                    &Value::from(php_array!["csrf_protection" => false]),
                ],
            );
    }
    this.get("container")?
        .call("get", &[&Value::from("form.factory")])?
        .call("create", &[type_, object])
}

/// `handleExpiredToken()`.
fn handle_expired_token(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = &args[1];
    let user = &args[2];
    user.call("setPasswordResetToken", &[&Value::Null])?;
    user.call("setPasswordRequestedAt", &[&Value::Null])?;
    this.get("manager")?.call("flush", &[])?;
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call("createRestView", &[configuration, user, &Value::from(400)]);
    }
    this.call(
        "addTranslatedFlash",
        &[
            &Value::from("error"),
            &Value::from("sylius.user.expire_password_reset_token"),
        ],
    )?;
    let redirect_route_name = this.call(
        "getSyliusAttribute",
        &[request, &Value::from("redirect"), &Value::Null],
    )?;
    assert::not_null(&[
        &redirect_route_name,
        &Value::from("Redirect is not configured."),
    ])?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("container")?
            .call("get", &[&Value::from("router")])?
            .call("generate", &[&redirect_route_name])?],
    )
}

/// `handleResetPasswordRequest()`.
fn handle_reset_password_request(this: &Value, args: &[Value]) -> Outcome {
    let generator = &args[0];
    let user = &args[1];
    let sender_event = &args[2];
    user.call(
        "setPasswordResetToken",
        &[&generator.call("generate", &[])?],
    )?;
    user.call("setPasswordRequestedAt", &[&construct("DateTime", &[])?])?;
    let manager = this.get("container")?.call(
        "get",
        &[&Value::from("doctrine.orm.default_entity_manager")],
    )?;
    manager.call("persist", &[user])?;
    manager.call("flush", &[])?;
    let dispatcher = this
        .get("container")?
        .call("get", &[&Value::from("event_dispatcher")])?;
    dispatcher.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[user])?,
            sender_event,
        ],
    )?;
    Ok(Value::Null)
}

/// `handleResetPassword()`.
fn handle_reset_password(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = &args[1];
    let user = &args[2];
    let new_password = &args[3];
    user.call("setPlainPassword", &[new_password])?;
    user.call("setPasswordResetToken", &[&Value::Null])?;
    user.call("setPasswordRequestedAt", &[&Value::Null])?;
    let dispatcher = this
        .get("container")?
        .call("get", &[&Value::from("event_dispatcher")])?;
    dispatcher.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[user])?,
            &Value::from("sylius.user.pre_password_reset"),
        ],
    )?;
    this.get("manager")?.call("flush", &[])?;
    this.call(
        "addTranslatedFlash",
        &[
            &Value::from("success"),
            &Value::from("sylius.user.reset_password"),
        ],
    )?;
    dispatcher.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[user])?,
            &Value::from("sylius.user.post_password_reset"),
        ],
    )?;
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[configuration, &Value::Null, &Value::from(204)],
        );
    }
    let redirect_route_name = this.call(
        "getSyliusAttribute",
        &[request, &Value::from("redirect"), &Value::Null],
    )?;
    assert::not_null(&[
        &redirect_route_name,
        &Value::from("Redirect is not configured."),
    ])?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("container")?
            .call("get", &[&Value::from("router")])?
            .call("generate", &[&redirect_route_name])?],
    )
}

/// `handleChangePassword()`.
fn handle_change_password(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = &args[1];
    let user = &args[2];
    let new_password = &args[3];
    user.call("setPlainPassword", &[new_password])?;
    let dispatcher = this
        .get("container")?
        .call("get", &[&Value::from("event_dispatcher")])?;
    dispatcher.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[user])?,
            &Value::from("sylius.user.pre_password_change"),
        ],
    )?;
    this.get("manager")?.call("flush", &[])?;
    this.call(
        "addTranslatedFlash",
        &[
            &Value::from("success"),
            &Value::from("sylius.user.change_password"),
        ],
    )?;
    dispatcher.call(
        "dispatch",
        &[
            &construct(r"Symfony\Component\EventDispatcher\GenericEvent", &[user])?,
            &Value::from("sylius.user.post_password_change"),
        ],
    )?;
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call(
            "createRestView",
            &[configuration, &Value::Null, &Value::from(204)],
        );
    }
    let redirect_route_name = this.call(
        "getSyliusAttribute",
        &[request, &Value::from("redirect"), &Value::Null],
    )?;
    assert::not_null(&[
        &redirect_route_name,
        &Value::from("Redirect is not configured."),
    ])?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this
            .get("container")?
            .call("get", &[&Value::from("router")])?
            .call("generate", &[&redirect_route_name])?],
    )
}

/// `getUser()`.
fn get_user(this: &Value, _: &[Value]) -> Outcome {
    let user = this.call_of(
        r"Sylius\Bundle\ResourceBundle\Controller\ResourceController",
        "getUser",
        &[],
    )?;
    let authorization_checker = this
        .get("container")?
        .call("get", &[&Value::from("security.authorization_checker")])?;
    if authorization_checker
        .call("isGranted", &[&Value::from("IS_AUTHENTICATED_REMEMBERED")])?
        .is_truthy()
        && user.is_a(r"Sylius\Component\User\Model\UserInterface")
    {
        return Ok(user);
    }
    Ok(Value::Null)
}

/// `getSyliusAttribute()`.
fn get_sylius_attribute(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let attribute = &args[1];
    let default = &args[2];
    let attributes = request.get("attributes")?.call(
        "get",
        &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
    )?;
    Ok(match attributes.item(attribute)? {
        Value::Null => default.clone(),
        value => value,
    })
}
