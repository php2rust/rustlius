//! Port of sylius/money-bundle: formats of amounts.
//!
//! Upstream: sylius/money-bundle

pub mod form;
pub mod formatter;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::exception::Result;

/// The bundle of sylius/money-bundle.
#[derive(Debug)]
pub struct SyliusMoneyBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusMoneyBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\MoneyBundle\\SyliusMoneyBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\MoneyBundle\\DependencyInjection\\SyliusMoneyExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/MoneyBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        form::declare();
        twig::declare();
        formatter::declare();
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new("sylius_money")?;
        let root = tree.get_root_node().children();
        root.scalar_node("locale")?
            .default_value("en")?
            .cannot_be_empty()?;
        root.scalar_node("currency")?
            .default_value("USD")?
            .cannot_be_empty()?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services
            .container()
            .set_parameter("sylius_money.locale", config::get(config, "locale").clone())?;
        services.load("services")?;
        Ok(())
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        if !services.container().has_extension("sylius_currency") {
            return Some(Ok(()));
        }
        Some(services.load("services/integrations/currency"))
    }
}
