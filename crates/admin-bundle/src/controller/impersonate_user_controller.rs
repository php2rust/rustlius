//! `ImpersonateUserController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Controller/ImpersonateUserController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Controller\ImpersonateUserController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Security\UserImpersonatorInterface",
            r"Sylius\Bundle\UserBundle\Provider\UserProviderInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
            r"Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface",
        ])
        .property("private UserImpersonatorInterface $impersonator")
        .property("private AuthorizationCheckerInterface $authorizationChecker")
        .property("private UserProviderInterface $userProvider")
        .property("private RouterInterface $router")
        .property("private string $authorizationRole")
        .method(
            "__construct(\
                 UserImpersonatorInterface $impersonator, AuthorizationCheckerInterface \
                 $authorizationChecker, UserProviderInterface $userProvider, RouterInterface \
                 $router, string $authorizationRole)",
            constructor,
        )
        .method(
            "impersonateAction(Request $request, string $username): Response",
            impersonate_action,
        )
        .method(
            "private addFlash(Request $request, string $username): void",
            add_flash,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("impersonator", args[0].clone())?;
    this.set("authorizationChecker", args[1].clone())?;
    this.set("userProvider", args[2].clone())?;
    this.set("router", args[3].clone())?;
    this.set("authorizationRole", args[4].clone())?;
    Ok(Value::Null)
}

/// `impersonateAction()`.
fn impersonate_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let username = &args[1];
    if !this
        .get("authorizationChecker")?
        .call("isGranted", &[&this.get("authorizationRole")?])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[&Value::from(401)],
        )?);
    }
    let user = this
        .get("userProvider")?
        .call("loadUserByUsername", &[username])?;
    assert::is_instance_of(&[
        &user,
        &Value::from(r"Sylius\Component\User\Model\UserInterface"),
    ])?;
    this.get("impersonator")?.call("impersonate", &[&user])?;
    this.call("addFlash", &[request, username])?;
    let customer_id = if user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        user.call("getCustomer", &[])?.call("getId", &[])?
    } else {
        user.call("getId", &[])?
    };
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.get("router")?.call(
            "generate",
            &[
                &Value::from("sylius_admin_customer_show"),
                &Value::from(php_array!["id" => customer_id.clone()]),
            ],
        )?],
    )
}

/// `addFlash()`.
fn add_flash(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let username = &args[1];
    let session = request.call("getSession", &[])?;
    session.call("getFlashBag", &[])?.call("add", &[&Value::from("success"), &Value::from(php_array!["message" => "sylius.customer.impersonate", "parameters" => Value::from(php_array!["%name%" => username.clone()])])])?;
    Ok(Value::Null)
}
