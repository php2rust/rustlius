//! The commands of the shop: `console COMMAND`.
//!
//! `SHOP_ROOT` is the directory of the shop, and `SHOP_RECORD` the directory
//! of `oracle/record_container.php`.
//!
//! Upstream: sylius/sylius bin/console

use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::{env, process};

use shop_kernel::classes::Install;
use shop_kernel::kernel::ShopKernel;
use symfony_console::application::Application;
use symfony_console_dependency_injection::command_loader::command_loader_of;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::kernel::{AbstractKernel, KernelInterface as _};
use symfony_dotenv::{Dotenv, Globals};
use symfony_framework_bundle::kernel::MicroKernel;
use symfony_http_kernel::kernel::Kernel;

fn run() -> Result<i64, Box<dyn Error>> {
    let path = |name: &str| {
        env::var_os(name)
            .map(PathBuf::from)
            .ok_or_else(|| format!("The environment variable {name} is missing."))
    };
    let root = path("SHOP_ROOT")?.display().to_string();
    let install = Install::read(&path("SHOP_RECORD")?.join("classes.json"), &root)?;
    install.declare_packages();
    let mut globals = Globals::from_process(true);
    Dotenv::new()
        .boot_env(
            &mut globals,
            &format!("{root}/.env"),
            "dev",
            &["test"],
            false,
        )
        .map_err(|error| error.to_string())?;
    let text = |name: &str| {
        globals
            .server
            .get(&name.into())
            .and_then(php2rs_compatibility_tools::value::value::Value::to_php_string)
            .map(|value| value.to_string_lossy().into_owned())
    };
    let environment = text("APP_ENV").unwrap_or_else(|| "dev".to_owned());
    let is_debug = text("APP_DEBUG").is_some_and(|debug| !matches!(debug.as_str(), "" | "0"));
    let kernel = AbstractKernel::with_globals(
        &environment,
        is_debug,
        Kernel::wrap(MicroKernel::new(ShopKernel::new(
            &install,
            &root,
            Arc::new(|bundle| bundle),
        ))),
        Arc::new(Mutex::new(globals)),
    )
    .map_err(|error| error.to_string())?;
    kernel.boot().map_err(|error| error.to_string())?;
    let container = kernel.get_container().map_err(|error| error.to_string())?;
    let loader = container
        .get("console.command_loader", InvalidBehavior::Exception)
        .map_err(|error| error.to_string())?
        .and_then(|loader| command_loader_of(&loader))
        .ok_or("The container has no commands.")?;
    // The application of FrameworkBundle also makes each command that has no
    // name at compile time. Two of these have no Rust class yet.
    let mut application = Application::new("Symfony", "");
    application.set_command_loader(loader);
    application
        .run_default()
        .map_err(|error| error.to_string().into())
}

#[tokio::main]
async fn main() -> ExitCode {
    // The commands wait for the database on this thread.
    match run() {
        Ok(code) => process::exit(i32::try_from(code).unwrap_or(1)),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
