//! `pagerfanta/pagerfanta lib/Core/Exception`.
//!
//! Upstream: pagerfanta/pagerfanta lib/Core/Exception

pub mod invalid_argument_exception;
pub mod invalid_cursor_exception;
pub mod less_than1_current_page_exception;
pub mod less_than1_max_pages_exception;
pub mod less_than1_max_per_page_exception;
pub mod logic_exception;
pub mod not_valid_current_page_exception;
pub mod not_valid_max_per_page_exception;
pub mod not_valid_result_count_exception;
pub mod out_of_bounds_exception;
pub mod out_of_range_current_page_exception;
pub mod runtime_exception;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    invalid_argument_exception::declare();
    invalid_cursor_exception::declare();
    not_valid_current_page_exception::declare();
    less_than1_current_page_exception::declare();
    not_valid_max_per_page_exception::declare();
    less_than1_max_pages_exception::declare();
    less_than1_max_per_page_exception::declare();
    logic_exception::declare();
    runtime_exception::declare();
    not_valid_result_count_exception::declare();
    out_of_bounds_exception::declare();
    out_of_range_current_page_exception::declare();
}
