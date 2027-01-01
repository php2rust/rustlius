//! The route file that is PHP code: the routes of Payum for the shop.
//!
//! Upstream: sylius/payum-bundle `Resources/config/routing/integrations/sylius_shop.php`

use package_bundle::Package;
use php2rs_compatibility_tools::value::Value;
use symfony_config::Error;
use symfony_finder::embedded;
use symfony_routing::loader::configurator::RoutingConfigurator;
use symfony_routing::loader::{PhpFile, register_port};

/// Puts the file in the program, with the code that it runs. The port has
/// the version of payum/payum-bundle with YAML files.
pub fn declare() {
    let file = "Resources/config/routing/integrations/sylius_shop.php";
    let path = format!("{}/{file}", super::SyliusPayumBundle::PATH);
    register_port(&embedded::embed(&path, b""), PhpFile::callable(configure));
}

fn configure(routes: &RoutingConfigurator) -> Result<(), Error> {
    for name in ["authorize", "capture", "notify"] {
        let file = format!("@PayumBundle/Resources/config/routing/{name}.yaml");
        routes.import(file, None, false, &Value::Null)?;
    }
    Ok(())
}
