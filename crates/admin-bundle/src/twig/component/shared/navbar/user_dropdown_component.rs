//! `UserDropdownComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shared/Navbar/UserDropdownComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Shared\Navbar\UserDropdownComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Bundle\AdminBundle\Provider\LoggedInAdminUserProviderInterface",
            r"Sylius\Component\Core\Model\AdminUserInterface",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .property("protected readonly UrlGeneratorInterface $urlGenerator")
        .property(
            "protected readonly LoggedInAdminUserProviderInterface $loggedInAdminUserProvider",
        )
        .method(
            "__construct(\
                 UrlGeneratorInterface $urlGenerator, LoggedInAdminUserProviderInterface \
                 $loggedInAdminUserProvider)",
            constructor,
        )
        .method("getUser(): AdminUserInterface", get_user)
        .method("getMenuItems(): array", get_menu_items)
        .attribute("getUser", "ExposeInTemplate", &[("name", "user".into())])
        .attribute(
            "getMenuItems",
            "ExposeInTemplate",
            &[("name", "menu_items".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("urlGenerator", args[0].clone())?;
    this.set("loggedInAdminUserProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `getUser()`.
fn get_user(this: &Value, _: &[Value]) -> Outcome {
    let user = this
        .get("loggedInAdminUserProvider")?
        .call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Err(php::exception(
            "RuntimeException",
            &[&php::concat(&[
                &Value::from("User must be an instance of "),
                &Value::from(r"Sylius\Component\Core\Model\AdminUserInterface"),
                &Value::from("."),
            ])?],
        )?);
    }
    Ok(user)
}

/// `getMenuItems()`.
fn get_menu_items(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        Value::from(
            php_array!["title" => "sylius.ui.my_account", "url" => this.get("urlGenerator")?.call("generate", &[&Value::from("sylius_admin_admin_user_update"), &Value::from(php_array!["id" => this.call("getUser", &[])?.call("getId", &[])?])])?, "icon" => "tabler:user"]
        ),
        Value::from(
            php_array!["title" => "sylius.ui.logout", "url" => this.get("urlGenerator")?.call("generate", &[&Value::from("sylius_admin_logout")])?, "icon" => "tabler:logout"]
        ),
        Value::from(php_array!["type" => "divider"]),
        Value::from(
            php_array!["title" => "sylius.ui.documentation", "url" => "https://docs.sylius.com", "class" => "small text-muted", "attributes" => Value::from(php_array!["target" => "_blank", "rel" => "noopener"])]
        ),
        Value::from(
            php_array!["title" => "sylius.ui.join_slack", "url" => "https://sylius.com/slack", "class" => "small text-muted", "attributes" => Value::from(php_array!["target" => "_blank", "rel" => "noopener"])]
        ),
        Value::from(
            php_array!["title" => "sylius.ui.report_an_issue", "url" => "https://github.com/Sylius/Sylius/issues", "class" => "small text-muted", "attributes" => Value::from(php_array!["target" => "_blank", "rel" => "noopener"])]
        )
    ]))
}
