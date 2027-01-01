//! The kernel of the shop, for the tests that use its services.

use std::env;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use shop_kernel::classes::Install;
use shop_kernel::kernel::ShopKernel;
use symfony_dependency_injection::kernel::{AbstractKernel, KernelInterface as _};
use symfony_dotenv::{Dotenv, Globals};
use symfony_framework_bundle::kernel::{MicroAppKernel, MicroKernel};
use symfony_http_kernel::kernel::Kernel;

/// A path from the environment variable `name`.
pub fn path(name: &str, default: &str) -> PathBuf {
    env::var_os(name).map_or_else(|| PathBuf::from(default), PathBuf::from)
}

/// The directory of the shop.
pub fn root() -> String {
    path("SHOP_ROOT", "/tmp/sylius/core").display().to_string()
}

/// The directory of what the recorders wrote.
pub fn record() -> PathBuf {
    path("SHOP_RECORD", "/tmp/sylius/data")
}

/// The started kernel, with the environment of the `.env` files.
pub fn kernel() -> Arc<MicroAppKernel<ShopKernel>> {
    core::declare();
    currency::declare();
    inventory::declare();
    locale::declare();
    shop_payum_bundle::declare();
    let root = root();
    let install = Install::read(&record().join("classes.json"), &root).expect("the recording");
    install.declare_packages();
    let mut globals = Globals::new();
    Dotenv::new()
        .boot_env(
            &mut globals,
            &format!("{root}/.env"),
            "prod",
            &["test"],
            false,
        )
        .expect("the environment");
    let kernel = AbstractKernel::with_globals(
        "prod",
        false,
        Kernel::wrap(MicroKernel::new(ShopKernel::new(
            &install,
            &root,
            Arc::new(|bundle| bundle),
        ))),
        Arc::new(Mutex::new(globals)),
    )
    .expect("the kernel");
    kernel.boot().expect("boot()");
    kernel
}
