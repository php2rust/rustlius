//! `symfony/webpack-encore-bundle src/Event`.
//!
//! Upstream: symfony/webpack-encore-bundle src/Event

pub mod render_asset_tag_event;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    render_asset_tag_event::declare();
}
