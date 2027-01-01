//! The services of each kind of user, such as `shop` and `admin`.
//!
//! Upstream: sylius/user-bundle DependencyInjection/SyliusUserExtension.php

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

/// The `user` of each kind.
fn kinds(users: &PhpArray) -> impl Iterator<Item = (String, PhpArray)> + '_ {
    users.iter().map(|(kind, parts)| {
        let user = config::at(parts, "user").as_array().cloned();
        (config::key(kind), user.unwrap_or_default())
    })
}

/// The value `name` of the token in `section`.
fn token(user: &PhpArray, section: &str, name: &str) -> Value {
    config::at(config::at(config::get(user, section), "token"), name).clone()
}

/// `createParameters()`.
pub fn add_parameters(users: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    for (kind, user) in kinds(users) {
        container.set_parameter(
            &format!("sylius.{kind}_user.token.password_reset.ttl"),
            token(&user, "resetting", "ttl"),
        )?;
    }
    Ok(())
}

/// `createServices()`.
pub fn add_services(users: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    for (kind, user) in kinds(users) {
        let model = config::at(config::get(&user, "classes"), "model").clone();
        add_token_generators(&kind, &user, container)?;
        add_reloader(&kind, container)?;
        add_last_login_listener(&kind, &model, &user, container)?;
        add_providers(&kind, model, container)?;
        add_delete_listener(&kind, container)?;
    }
    Ok(())
}

fn add_token_generators(
    kind: &str,
    user: &PhpArray,
    container: &mut ContainerBuilder,
) -> Result<()> {
    const TOKENS: [(&str, &str); 2] = [
        ("password_reset", "resetting"),
        ("email_verification", "verification"),
    ];
    for (name, section) in TOKENS {
        let checker = Definition::new(
            Some("Sylius\\Component\\User\\Security\\Checker\\TokenUniquenessChecker"),
            php_array![
                reference(format!("sylius.repository.{kind}_user")),
                token(user, section, "field_name"),
            ],
        );
        container.set_definition(
            &format!("sylius.{kind}_user.token_uniqueness_checker.{name}"),
            checker,
        )?;
    }
    for (name, section) in TOKENS {
        let generator = Definition::new(
            Some("Sylius\\Component\\User\\Security\\Generator\\UniqueTokenGenerator"),
            php_array![
                reference("sylius.random_generator"),
                reference(format!(
                    "sylius.{kind}_user.token_uniqueness_checker.{name}"
                )),
                token(user, section, "length"),
            ],
        );
        generator.set_public(true);
        container.set_definition(
            &format!("sylius.{kind}_user.token_generator.{name}"),
            generator,
        )?;
    }
    Ok(())
}

fn add_reloader(kind: &str, container: &mut ContainerBuilder) -> Result<()> {
    let id = format!("sylius.{kind}_user.reloader");
    let reloader = Definition::new(
        Some("Sylius\\Bundle\\UserBundle\\Reloader\\UserReloader"),
        php_array![reference(format!("sylius.manager.{kind}_user"))],
    );
    container.set_definition(&id, reloader)?;
    let listener = Definition::new(
        Some("Sylius\\Bundle\\UserBundle\\EventListener\\UserReloaderListener"),
        php_array![reference(id)],
    );
    for event in ["post_create", "post_update"] {
        listener.add_tag(
            "kernel.event_listener",
            php_array!["event" => format!("sylius.{kind}_user.{event}"), "method" => "reloadUser"],
        );
    }
    container.set_definition(&format!("sylius.listener.{kind}_user.reloader"), listener)?;
    Ok(())
}

fn add_last_login_listener(
    kind: &str,
    model: &Value,
    user: &PhpArray,
    container: &mut ContainerBuilder,
) -> Result<()> {
    let listener = Definition::new(
        Some("Sylius\\Bundle\\UserBundle\\EventListener\\UserLastLoginSubscriber"),
        php_array![
            reference(format!("sylius.manager.{kind}_user")),
            model.clone(),
            config::get(user, "login_tracking_interval").clone(),
        ],
    );
    listener.add_tag("kernel.event_subscriber", PhpArray::new());
    container.set_definition(&format!("sylius.listener.{kind}_user_last_login"), listener)?;
    Ok(())
}

fn add_delete_listener(kind: &str, container: &mut ContainerBuilder) -> Result<()> {
    let listener = Definition::new(
        Some("Sylius\\Bundle\\UserBundle\\EventListener\\UserDeleteListener"),
        php_array![
            reference("security.token_storage"),
            reference("request_stack")
        ],
    );
    listener.add_tag(
        "kernel.event_listener",
        php_array!["event" => format!("sylius.{kind}_user.pre_delete"), "method" => "deleteUser"],
    );
    container.set_definition(&format!("sylius.listener.{kind}_user_delete"), listener)?;
    Ok(())
}

fn add_providers(kind: &str, model: Value, container: &mut ContainerBuilder) -> Result<()> {
    let id = format!("sylius.{kind}_user_provider");
    let parent = Definition::new(
        Some("Sylius\\Bundle\\UserBundle\\Provider\\AbstractUserProvider"),
        php_array![
            model,
            reference(format!("sylius.repository.{kind}_user")),
            reference("sylius.canonicalizer"),
        ],
    );
    parent.set_abstract(true).set_lazy(true);
    container.set_definition(&id, parent)?;
    for (name, class) in [
        ("email_based", "EmailProvider"),
        ("name_based", "UsernameProvider"),
        ("email_or_name_based", "UsernameOrEmailProvider"),
    ] {
        let provider = Definition::child(&id);
        provider.set_class(Some(&format!(
            "Sylius\\Bundle\\UserBundle\\Provider\\{class}"
        )));
        container.set_definition(&format!("{id}.{name}"), provider)?;
    }
    Ok(())
}
