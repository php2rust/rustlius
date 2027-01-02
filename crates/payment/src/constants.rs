//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Payment\Model\PaymentInterface",
        &[],
        &[
            ("STATE_AUTHORIZED", Value::from("authorized")),
            ("STATE_CART", Value::from("cart")),
            ("STATE_NEW", Value::from("new")),
            ("STATE_PROCESSING", Value::from("processing")),
            ("STATE_COMPLETED", Value::from("completed")),
            ("STATE_FAILED", Value::from("failed")),
            ("STATE_CANCELLED", Value::from("cancelled")),
            ("STATE_REFUNDED", Value::from("refunded")),
            ("STATE_UNKNOWN", Value::from("unknown")),
        ],
    );
    constants(
        r"Sylius\Component\Payment\Repository\PaymentMethodRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Payment\Encryption\EncrypterInterface",
        &[],
        &[
            ("ENCRYPTION_SUFFIX", Value::from("#ENCRYPTED")),
            ("ENCRYPTION_SUFFIX_LENGTH", Value::Int(10)),
        ],
    );
    constants(
        r"Sylius\Component\Payment\Model\PaymentRequestInterface",
        &[],
        &[
            ("STATE_CANCELLED", Value::from("cancelled")),
            ("STATE_COMPLETED", Value::from("completed")),
            ("STATE_FAILED", Value::from("failed")),
            ("STATE_NEW", Value::from("new")),
            ("STATE_PROCESSING", Value::from("processing")),
            ("ACTION_CAPTURE", Value::from("capture")),
            ("ACTION_AUTHORIZE", Value::from("authorize")),
            ("ACTION_REFUND", Value::from("refund")),
            ("ACTION_CANCEL", Value::from("cancel")),
            ("ACTION_STATUS", Value::from("status")),
            ("ACTION_SYNC", Value::from("sync")),
            ("ACTION_PAYOUT", Value::from("payout")),
            ("ACTION_NOTIFY", Value::from("notify")),
        ],
    );
    constants(
        r"Sylius\Component\Payment\PaymentRequestTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_payment_request")),
            ("TRANSITION_COMPLETE", Value::from("complete")),
            ("TRANSITION_CANCEL", Value::from("cancel")),
            ("TRANSITION_FAIL", Value::from("fail")),
            ("TRANSITION_PROCESS", Value::from("process")),
        ],
    );
    constants(
        r"Sylius\Component\Payment\PaymentTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_payment")),
            ("TRANSITION_CREATE", Value::from("create")),
            ("TRANSITION_PROCESS", Value::from("process")),
            ("TRANSITION_COMPLETE", Value::from("complete")),
            ("TRANSITION_FAIL", Value::from("fail")),
            ("TRANSITION_CANCEL", Value::from("cancel")),
            ("TRANSITION_AUTHORIZE", Value::from("authorize")),
            ("TRANSITION_REFUND", Value::from("refund")),
            ("TRANSITION_VOID", Value::from("void")),
        ],
    );
    constants(
        r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
}
