//! `new Session($storage)`, `new MockArraySessionStorage()` and
//! `new Request()`.
//!
//! Upstream: symfony/http-foundation Session/Session.php Session/Storage/MockArraySessionStorage.php Request.php

use std::sync::Arc;

use php_class::prelude::*;
use php_class::service::register_constructor;
use php2rs_compatibility_tools::value::{Handle, PhpArray, PhpObject};
use symfony_http_foundation::request::Request;
use symfony_http_foundation::request_object::{CLASS as REQUEST, RequestObject};
use symfony_http_foundation::session::Session;
use symfony_http_foundation::session::storage::mock_array_session_storage::MockArraySessionStorage;
use symfony_http_foundation::session::storage::session_storage_interface::SessionStorageInterface;
use symfony_http_foundation::session_object::SessionObject;

/// The name of the class of a session.
pub const SESSION: &str = r"Symfony\Component\HttpFoundation\Session\Session";
/// The name of the class of a session storage in memory.
pub const MOCK_STORAGE: &str =
    r"Symfony\Component\HttpFoundation\Session\Storage\MockArraySessionStorage";

/// A session storage, which the code of the shop only gives to a session.
#[derive(Debug)]
struct StorageObject(Arc<MockArraySessionStorage>);

impl PhpObject for StorageObject {
    fn class(&self) -> &'static str {
        MOCK_STORAGE
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// Registers the constructors.
pub fn declare() {
    register_constructor(MOCK_STORAGE, |_| {
        let storage = MockArraySessionStorage::new("MOCKSESSID", None);
        Ok(Value::new_object(StorageObject(Arc::new(storage))))
    });
    register_constructor(SESSION, session);
    register_constructor(REQUEST, |_| {
        Ok(RequestObject::value(Handle::new(Request::default())))
    });
}

/// `new Session($storage)`. Without a storage PHP takes its native one, and
/// only the session factory of the kernel makes that.
fn session(arguments: &[Value]) -> Outcome {
    let storage = arguments
        .first()
        .and_then(Value::as_object)
        .and_then(|storage| storage.downcast_ref::<StorageObject>())
        .map(|storage| Arc::clone(&storage.0) as Arc<dyn SessionStorageInterface>)
        .ok_or_else(|| Thrown::new("LogicException", "A session needs its storage here.", 0))?;
    let session = Session::new(storage, None, None, None)
        .map_err(|error| Thrown::new("RuntimeException", error.to_string(), 0))?;
    Ok(SessionObject::value(Arc::new(session)))
}
