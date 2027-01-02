//! `OfflineGatewayFactory`.
//!
//! Upstream: payum/offline/Payum/Offline/OfflineGatewayFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Offline\OfflineGatewayFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\GatewayFactory")
        .import(&[r"Payum\Core\Bridge\Spl\ArrayObject"])
        .method(
            "protected populateConfig(ArrayObject $config)",
            populate_config,
        )
        .register();
}

/// `populateConfig()`.
fn populate_config(_: &Value, args: &[Value]) -> Outcome {
    let config = &args[0];
    config.call("defaults", &[&Value::from(php_array!["payum.factory_name" => "offline", "payum.factory_title" => "Offline", "payum.action.capture" => construct(r"Payum\Offline\Action\CaptureAction", &[])?, "payum.action.authorize" => construct(r"Payum\Offline\Action\AuthorizeAction", &[])?, "payum.action.payout" => construct(r"Payum\Offline\Action\PayoutAction", &[])?, "payum.action.refund" => construct(r"Payum\Offline\Action\RefundAction", &[])?, "payum.action.status" => construct(r"Payum\Offline\Action\StatusAction", &[])?, "payum.action.convert_payment" => construct(r"Payum\Offline\Action\ConvertPaymentAction", &[])?, "payum.action.convert_payout" => construct(r"Payum\Offline\Action\ConvertPayoutAction", &[])?])])?;
    Ok(Value::Null)
}
