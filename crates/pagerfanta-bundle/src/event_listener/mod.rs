//! `babdev/pagerfanta-bundle src/EventListener`.
//!
//! Upstream: babdev/pagerfanta-bundle src/EventListener

pub mod convert_invalid_cursor_to_bad_request_listener;
pub mod convert_not_valid_current_page_to_not_found_listener;
pub mod convert_not_valid_max_per_page_to_not_found_listener;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    convert_invalid_cursor_to_bad_request_listener::declare();
    convert_not_valid_current_page_to_not_found_listener::declare();
    convert_not_valid_max_per_page_to_not_found_listener::declare();
}
