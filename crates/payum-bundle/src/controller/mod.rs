//! `payum/payum-bundle/Controller`.
//!
//! Upstream: payum/payum-bundle/Controller

pub mod authorize_controller;
pub mod cancel_controller;
pub mod capture_controller;
pub mod notify_controller;
pub mod payout_controller;
pub mod payum_controller;
pub mod refund_controller;
pub mod sync_controller;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    payum_controller::declare();
    authorize_controller::declare();
    cancel_controller::declare();
    capture_controller::declare();
    notify_controller::declare();
    payout_controller::declare();
    refund_controller::declare();
    sync_controller::declare();
}
