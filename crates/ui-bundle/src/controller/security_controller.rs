//! `SecurityController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Controller/SecurityController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UiBundle\Controller\SecurityController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
            r"Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface",
            r"Symfony\Component\Security\Http\Authentication\AuthenticationUtils",
            r"Twig\Environment",
        ])
        .property("private AuthenticationUtils $authenticationUtils")
        .property("private FormFactoryInterface $formFactory")
        .property("private Environment $templatingEngine")
        .property("private AuthorizationCheckerInterface $authorizationChecker")
        .property("private RouterInterface $router")
        .method(
            "__construct(\
                 AuthenticationUtils $authenticationUtils, FormFactoryInterface $formFactory, \
                 Environment $templatingEngine, AuthorizationCheckerInterface \
                 $authorizationChecker, RouterInterface $router)",
            constructor,
        )
        .method("loginAction(Request $request): Response", login_action)
        .method("checkAction(Request $request): void", check_action)
        .method("logoutAction(Request $request): void", logout_action)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("authenticationUtils", args[0].clone())?;
    this.set("formFactory", args[1].clone())?;
    this.set("templatingEngine", args[2].clone())?;
    this.set("authorizationChecker", args[3].clone())?;
    this.set("router", args[4].clone())?;
    Ok(Value::Null)
}

/// `loginAction()`.
fn login_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let already_logged_in_redirect_route = request
        .get("attributes")?
        .call(
            "get",
            &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
        )?
        .item(&Value::from("logged_in_route"))?;
    if already_logged_in_redirect_route.is_truthy()
        && this
            .get("authorizationChecker")?
            .call("isGranted", &[&Value::from("IS_AUTHENTICATED_FULLY")])?
            .is_truthy()
    {
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("router")?
                .call("generate", &[&already_logged_in_redirect_route])?],
        );
    }
    let last_error = this
        .get("authenticationUtils")?
        .call("getLastAuthenticationError", &[])?;
    let last_username = this
        .get("authenticationUtils")?
        .call("getLastUsername", &[])?;
    let options = request.get("attributes")?.call(
        "get",
        &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
    )?;
    let template = match options.item(&Value::from("template"))? {
        Value::Null => "@SyliusUi/security/login.html.twig".into(),
        value => value,
    };
    let form_type = match options.item(&Value::from("form"))? {
        Value::Null => r"Sylius\Bundle\UiBundle\Form\Type\SecurityLoginType".into(),
        value => value,
    };
    let form = this
        .get("formFactory")?
        .call("createNamed", &[&Value::from(""), &form_type])?;
    construct(r"Symfony\Component\HttpFoundation\Response", &[&this.get("templatingEngine")?.call("render", &[&template, &Value::from(php_array!["form" => form.call("createView", &[])?, "last_username" => last_username.clone(), "last_error" => last_error.clone()])])?])
}

/// `checkAction()`.
fn check_action(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        "RuntimeException",
        &[&Value::from(
            "You must configure the check path to be handled by the firewall.",
        )],
    )?)
}

/// `logoutAction()`.
fn logout_action(_: &Value, _: &[Value]) -> Outcome {
    Err(php::exception(
        "RuntimeException",
        &[&Value::from(
            "You must configure the logout path to be handled by the firewall.",
        )],
    )?)
}
