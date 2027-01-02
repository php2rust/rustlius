//! Components of Symfony UX that are PHP classes: the traits that they use,
//! and their attributes for the libraries.
//!
//! Upstream: symfony/ux-live-component

pub mod component_tools;
pub mod component_with_form;
pub mod default_action;
pub mod live_collection;
mod live_form_utility;
mod register;
pub mod validatable_component;

pub use register::register_components;
