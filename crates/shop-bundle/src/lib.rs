//! Port of sylius/shop-bundle: the pages of the shop.
//!
//! Upstream: sylius/shop-bundle

mod checkout;
mod configuration;
mod constants;
pub mod controller;
pub mod event_listener;
pub mod form;
pub mod grid;
pub mod locale;
pub mod menu;
pub mod modifier;
pub mod router;
pub mod section_resolver;
pub mod theme;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_passes;
use package_bundle::registry::reference;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

/// The bundle of sylius/shop-bundle.
#[derive(Debug)]
pub struct SyliusShopBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusShopBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\ShopBundle\\SyliusShopBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ShopBundle\\DependencyInjection\\SyliusShopExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/ShopBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        dynamic_forms::declare();
        grid::declare();
        form::declare();
        controller::declare();
        menu::declare();
        twig::declare();
        theme::declare();
        section_resolver::declare();
        router::declare();
        modifier::declare();
        locale::declare();
        event_listener::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_passes(
            container,
            &[(
                "Sylius\\Bundle\\ShopBundle\\DependencyInjection\\Compiler\\LogoutListenerPass",
                add_logout_listener,
            )],
        )
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        for (name, value) in &config::array(config, "order_pay") {
            services.container().set_parameter(
                &format!("sylius_shop.order_pay.{}", config::key(name)),
                value.clone(),
            )?;
        }
        services.load("services")?;
        let switcher = config::string(config::get(config, "locale_switcher"));
        services.load(&format!("services/integrations/locale/{switcher}"))?;
        services.container().set_alias(
            "Sylius\\Bundle\\ShopBundle\\Locale\\LocaleSwitcherInterface",
            "sylius_shop.locale_switcher",
        )?;
        if services.has_bundle("SyliusAdminBundle")? {
            services.load("services/integrations/sylius_admin")?;
        }
        let mut container = services.container();
        container.set_parameter(
            "sylius_shop.firewall_context_name",
            config::get(config, "firewall_context_name").clone(),
        )?;
        container.set_parameter(
            "sylius_shop.product_grid.include_all_descendants",
            config::at(
                config::get(config, "product_grid"),
                "include_all_descendants",
            )
            .clone(),
        )?;
        let resolver = config::array(config, "checkout_resolver");
        if config::truthy(&resolver, "enabled") {
            checkout::define(&resolver, &mut container)?;
        }
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        let mut container = services.container();
        if container.has_extension("sylius_theme") {
            container.prepend_extension_config(
                "sylius_theme",
                php_array!["context" => "sylius_shop.theme.context.channel_based"],
            );
        }
        Some(Ok(()))
    }
}

/// `LogoutListenerPass`: the cart leaves the session when a customer
/// signs out.
fn add_logout_listener(container: &mut ContainerBuilder) -> Result<()> {
    const PARAMETER: &str = "sylius_shop.firewall_context_name";
    if !container.has_parameter(PARAMETER) {
        return Ok(());
    }
    let firewall = config::string(&container.get_parameter(PARAMETER)?);
    let dispatcher = format!("security.event_dispatcher.{firewall}");
    if !container.has_definition(&dispatcher) {
        return Ok(());
    }
    let listener = Definition::new(
        Some("Sylius\\Bundle\\ShopBundle\\EventListener\\ShopUserLogoutHandler"),
        php_array![
            reference("sylius.context.channel.composite"),
            reference("sylius_shop.storage.cart_session"),
        ],
    );
    listener.add_tag(
        "kernel.event_listener",
        php_array![
            "event" => "Symfony\\Component\\Security\\Http\\Event\\LogoutEvent",
            "dispatcher" => dispatcher,
            "method" => "onLogout",
        ],
    );
    listener.set_public(true);
    container.set_definition("sylius.handler.shop_user_logout", listener)?;
    Ok(())
}
