//! Runs the calls of the connection, which are asynchronous, in a command.

use std::future::Future;

use tokio::runtime::{Builder, Handle, RuntimeFlavor};
use tokio::task;

use crate::Result;
use crate::exception::runtime;

/// Runs a call to its end: on the runtime of the caller when there is one, or
/// on a new one.
pub fn block_on<T>(future: impl Future<Output = Result<T>>) -> Result<T> {
    if let Ok(handle) = Handle::try_current() {
        if handle.runtime_flavor() == RuntimeFlavor::CurrentThread {
            return Err(runtime(
                "A command cannot wait on a runtime with one thread.",
            ));
        }
        return task::block_in_place(|| handle.block_on(future));
    }
    let built = Builder::new_current_thread().enable_all().build();
    built
        .map_err(|error| runtime(error.to_string()))?
        .block_on(future)
}
