//! The kernel of the shop, for the tests that use its services.

#![expect(
    clippy::expect_used,
    reason = "a test without the kernel of the shop must stop"
)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::{env, fs, process};

use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use shop_kernel::classes::Install;
use shop_kernel::kernel::ShopKernel;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::kernel::{AbstractKernel, KernelInterface as _};
use symfony_dependency_injection::service_object::initialize_lazy_object;
use symfony_doctrine_bridge::form::values::ObjectManagerObject;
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
    kernel_with(Globals::new())
}

/// A service of a kernel.
pub fn service(kernel: &MicroAppKernel<ShopKernel>, id: &str) -> Result<Value> {
    let container = kernel.get_container().expect("the container");
    let service = container.get(id, InvalidBehavior::Exception)?;
    initialize_lazy_object(&service.expect("a service"))
}

/// The entity manager of a kernel.
pub fn entity_manager(kernel: &MicroAppKernel<ShopKernel>) -> Arc<dyn EntityManagerInterface> {
    let manager = service(kernel, "doctrine.orm.entity_manager").expect("the entity manager");
    ObjectManagerObject::entity_manager_of(&manager).expect("an entity manager")
}

/// The started kernel; `globals` win over the `.env` files.
pub fn kernel_with(mut globals: Globals) -> Arc<MicroAppKernel<ShopKernel>> {
    let root = root();
    let install = Install::read(&record().join("classes.json"), &root).expect("the recording");
    install.declare_packages();
    // Not that of the shop: PHP keeps its own cache there, with PHP code.
    let cache = env::temp_dir().join(format!("shop-cache/{}", process::id()));
    // With the file of a container, a start does not warm the cache: some
    // warmers need the HTTP API.
    let container = cache.join("prod/App_KernelProdContainer.php");
    fs::create_dir_all(cache.join("prod")).expect("the cache directory");
    fs::write(container, "").expect("the file of the container");
    let cache = cache.display().to_string();
    globals.server.insert("APP_CACHE_DIR", cache.into());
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
