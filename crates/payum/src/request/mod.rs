//! `payum/core Payum/Core/Request`.
//!
//! Upstream: payum/core Payum/Core/Request

pub mod authorize;
pub mod base_get_status;
pub mod cancel;
pub mod capture;
pub mod convert;
pub mod generic;
pub mod get_binary_status;
pub mod get_credit_card_token;
pub mod get_currency;
pub mod get_http_request;
pub mod get_human_status;
pub mod get_token;
pub mod notify;
pub mod obtain_credit_card;
pub mod payout;
pub mod refund;
pub mod render_template;
pub mod sync;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    generic::declare();
    authorize::declare();
    base_get_status::declare();
    cancel::declare();
    capture::declare();
    convert::declare();
    get_binary_status::declare();
    get_credit_card_token::declare();
    get_currency::declare();
    get_http_request::declare();
    get_human_status::declare();
    get_token::declare();
    notify::declare();
    obtain_credit_card::declare();
    payout::declare();
    refund::declare();
    render_template::declare();
    sync::declare();
}
