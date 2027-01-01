//! `sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/OrderPay/Provider

pub mod final_url_provider;
pub mod no_payment_pay_response_provider;
pub mod offline;
pub mod payment_request_after_pay_response_provider;
pub mod payment_request_pay_response_provider;
pub mod url_provider;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    final_url_provider::declare();
    no_payment_pay_response_provider::declare();
    offline::declare();
    payment_request_after_pay_response_provider::declare();
    payment_request_pay_response_provider::declare();
    url_provider::declare();
}
