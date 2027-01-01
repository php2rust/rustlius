//! The models.

pub mod user;
pub mod user_o_auth;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    user::declare();
    user_o_auth::declare();
}
