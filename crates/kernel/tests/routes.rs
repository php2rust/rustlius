//! Compares the routes with PHP (`oracle/record_routes.php`).

#![expect(
    clippy::unwrap_used,
    reason = "a record that cannot be read must stop the test"
)]

use std::fs;

use php2rs_compatibility_tools::value::{PhpArray, json, php_array};
use serde_json::Value as Json;
use symfony_dependency_injection::kernel::KernelInterface as _;
use symfony_routing::route::Route;
use symfony_routing::route_collection::RouteCollectionObject;

use crate::common;

/// The start of the names of the routes that API Platform makes: its
/// loader is not ported yet (see PLAN.md, phase 7).
const API: [&str; 3] = ["sylius_api_", "_api_", "api_"];

#[test]
fn the_routes_are_those_of_php() {
    let kernel = common::kernel();
    let router = common::service(&kernel, "router").unwrap();
    let collection = router
        .as_object()
        .and_then(|router| router.call_method("getRouteCollection", &[]))
        .expect("the method")
        .unwrap_or_else(|error| panic!("{}: {}", error.class, error.message.to_string_lossy()));
    let found = RouteCollectionObject::of(&collection).unwrap();
    let all: PhpArray = PhpArray::list(
        (found.lock().all().into_iter())
            .map(|(name, route)| describe(name.to_string_lossy().into_owned(), route).into()),
    );
    kernel.shutdown().unwrap();
    let made = json::encode(&all.into(), 0, 512).unwrap().json.unwrap();
    let file = common::path("SHOP_OUT", "/tmp/sylius/out").join("routes.json");
    fs::write(file, &made).unwrap();
    let recorded = fs::read(common::record().join("routes.json")).unwrap();
    assert!(
        read(made.as_bytes()) == read(&recorded),
        "run oracle/compare_routes.py"
    );
}

/// The same form as in the recorder.
fn describe(name: String, route: &Route) -> PhpArray {
    php_array![
        "name" => name,
        "path" => route.path().clone(),
        "host" => route.host().clone(),
        "methods" => route.methods().clone(),
        "schemes" => route.schemes().clone(),
        "defaults" => route.defaults().clone(),
        "requirements" => route.requirements().clone(),
        "options" => route.options().clone(),
        "condition" => route.condition().clone(),
    ]
}

/// The routes without those of API Platform.
fn read(routes: &[u8]) -> Vec<Json> {
    let routes: Vec<Json> = serde_json::from_slice(routes).unwrap();
    let is_api = |route: &Json| {
        let name = route["name"].as_str().unwrap();
        API.iter().any(|start| name.starts_with(start))
    };
    routes.into_iter().filter(|route| !is_api(route)).collect()
}
