//! Port of sylius/mailer-bundle: the emails of the shop.
//!
//! Upstream: sylius/mailer-bundle

mod configuration;
pub mod renderer;
pub mod sender;

use include_dir::{Dir, include_dir};
use package_bundle::pass::add_pass;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::PassType;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

const SENDER: Adapter = Adapter {
    alias: "sylius.email_sender.adapter",
    default: "sylius.email_sender.adapter.default",
    service: "sylius.email_sender.adapter.symfony_mailer",
    dependency: "mailer.mailer",
};

const RENDERER: Adapter = Adapter {
    alias: "sylius.email_renderer.adapter",
    default: "sylius.email_renderer.adapter.default",
    service: "sylius.email_renderer.adapter.twig",
    dependency: "twig",
};

/// The bundle of sylius/mailer-bundle.
#[derive(Debug)]
pub struct SyliusMailerBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusMailerBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\MailerBundle\\SyliusMailerBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\MailerBundle\\DependencyInjection\\SyliusMailerExtension";
    const PATH: &'static str = "sylius/mailer-bundle/src/Bundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        mailer::declare();
        sender::declare();
        renderer::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_pass(
            container,
            "Sylius\\Bundle\\MailerBundle\\DependencyInjection\\Compiler\\SenderAdapterPass",
            |container| SENDER.choose(container),
            PassType::BeforeOptimization,
            -256,
        )?;
        add_pass(
            container,
            "Sylius\\Bundle\\MailerBundle\\DependencyInjection\\Compiler\\RendererAdapterPass",
            |container| RENDERER.choose(container),
            PassType::BeforeOptimization,
            -256,
        )
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        configuration::tree()
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        let mut container = services.container();
        for (option, adapter) in [("sender_adapter", SENDER), ("renderer_adapter", RENDERER)] {
            if config::isset(config, option) {
                let service = config::string(config::get(config, option));
                container
                    .set_alias(adapter.alias, service)?
                    .set_public(true);
            }
        }
        let sender = config::array(config, "sender");
        for (name, value) in [
            ("sender_name", config::get(&sender, "name")),
            ("sender_address", config::get(&sender, "address")),
            ("emails", config::get(config, "emails")),
        ] {
            container.set_parameter(&format!("sylius.mailer.{name}"), value.clone())?;
        }
        let templates = if config::isset(config, "templates") {
            config::get(config, "templates").clone()
        } else {
            Value::from(php_array!["Default" => "@SyliusMailer/default.html.twig"])
        };
        container.set_parameter("sylius.mailer.templates", templates)
    }
}

/// An adapter of the mailer, used if the service that it needs exists.
#[derive(Clone, Copy, Debug)]
struct Adapter {
    alias: &'static str,
    default: &'static str,
    service: &'static str,
    dependency: &'static str,
}

impl Adapter {
    /// `AdapterPass::processAdapters()`.
    fn choose(self, container: &mut ContainerBuilder) -> Result<()> {
        if !container.has(self.dependency) {
            container.remove_definition(self.service);
        }
        if container.has_alias(self.alias) {
            return Ok(());
        }
        for adapter in [self.service, self.default] {
            if container.has_definition(adapter) {
                container.set_alias(self.alias, adapter)?.set_public(true);
                break;
            }
        }
        Ok(())
    }
}
