//! Starts the kernel of the shop, as the programs of `bin/` need it.
//!
//! Upstream: none

use std::error::Error;
use std::path::Path;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_compatibility_tools::value::value::Value;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::kernel::{AbstractKernel, KernelInterface as _};
use symfony_dotenv::{Dotenv, Globals};
use symfony_framework_bundle::kernel::{MicroAppKernel, MicroKernel};
use symfony_http_kernel::kernel::Kernel;
use symfony_twig_bridge::service::EnvironmentObject;
use ux_components::register_components;

use crate::classes::Install;
use crate::kernel::ShopKernel;

/// The value of a variable of the environment, as a text.
fn text(server: &PhpArray, name: &str) -> Option<String> {
    server
        .get(&name.into())
        .and_then(Value::to_php_string)
        .map(|value| value.to_string_lossy().into_owned())
}

/// The kernel of the shop in the directory `root`, started with the
/// variables of `globals` and of the `.env` files. `record` is the
/// directory of `oracle/record_container.php`.
///
/// # Errors
///
/// When the recording or a file of the configuration cannot be read.
pub fn start(
    root: &str,
    record: &Path,
    mut globals: Globals,
) -> Result<Arc<MicroAppKernel<ShopKernel>>, Box<dyn Error>> {
    let install = Install::read(&record.join("classes.json"), root)?;
    install.declare_packages();
    Dotenv::new()
        .boot_env(
            &mut globals,
            &format!("{root}/.env"),
            "dev",
            &["test"],
            false,
        )
        .map_err(|error| error.to_string())?;
    let environment = text(&globals.server, "APP_ENV").unwrap_or_else(|| "dev".to_owned());
    let is_debug =
        text(&globals.server, "APP_DEBUG").is_some_and(|debug| !matches!(debug.as_str(), "" | "0"));
    let shop = ShopKernel::new(&install, root, Arc::new(|bundle| bundle)).without_api_listeners();
    register_components().map_err(|error| error.to_string())?;
    let kernel = AbstractKernel::with_globals(
        &environment,
        is_debug,
        Kernel::wrap(MicroKernel::new(shop)),
        Arc::new(Mutex::new(globals)),
    )
    .map_err(|error| error.to_string())?;
    kernel.boot().map_err(|error| error.to_string())?;
    Ok(kernel)
}

/// Reads the templates when the program runs, as PHP does.
///
/// # Errors
///
/// When the container cannot make the service `twig`.
pub fn read_templates(kernel: &MicroAppKernel<ShopKernel>) -> Result<(), Box<dyn Error>> {
    let container = kernel.get_container().map_err(|error| error.to_string())?;
    let twig = container
        .get("twig", InvalidBehavior::Exception)
        .map_err(|error| error.to_string())?
        .and_then(|twig| EnvironmentObject::of(&twig))
        .ok_or("The service \"twig\" is no environment.")?;
    twig.configure(|environment| environment.interpret_templates(true));
    Ok(())
}
