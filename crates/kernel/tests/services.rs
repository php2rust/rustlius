//! Makes each public service of the shop.

use std::collections::BTreeMap;
use std::fs;

use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::kernel::KernelInterface as _;
use symfony_dependency_injection::service_object::initialize_lazy_object;

use crate::common;

/// The services that cannot be made, by the reason.
#[test]
fn each_public_service_can_be_made() {
    let ids = fs::read_to_string(common::record().join("public_services.txt"))
        .expect("the recorded names");
    let kernel = common::kernel();
    let container = kernel.get_container().expect("the container");
    let mut failures: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for id in ids.lines() {
        let made = container
            .get(id, InvalidBehavior::Exception)
            .and_then(|service| {
                service
                    .map(|service| initialize_lazy_object(&service))
                    .transpose()
            });
        if let Err(error) = made {
            failures
                .entry(error.message().to_owned())
                .or_default()
                .push(id);
        }
    }
    let out = common::path("SHOP_OUT", "/tmp/sylius/out").join("services.txt");
    let mut text = String::new();
    for (message, ids) in &failures {
        text += &format!("{} {message}: {}\n", ids.len(), ids.join(" "));
    }
    fs::write(out, text).expect("the file");
    assert!(failures.is_empty(), "{} reasons", failures.len());
}
