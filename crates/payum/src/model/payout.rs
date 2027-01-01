//! `Payout`.
//!
//! Upstream: payum/core/Payum/Core/Model/Payout.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\Payout";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Model\PayoutInterface",
            r"Payum\Core\Model\DetailsAwareInterface",
            r"Payum\Core\Model\DetailsAggregateInterface",
        ])
        .property("protected $recipientId")
        .property("protected $recipientEmail")
        .property("protected $totalAmount")
        .property("protected $currencyCode")
        .property("protected $description")
        .property("protected $details")
        .method("__construct()", constructor)
        .getter("getRecipientId()", "recipientId")
        .setter("setRecipientId($recipientId)", "recipientId")
        .getter("getRecipientEmail()", "recipientEmail")
        .setter("setRecipientEmail($recipientEmail)", "recipientEmail")
        .getter("getTotalAmount()", "totalAmount")
        .setter("setTotalAmount($totalAmount)", "totalAmount")
        .getter("getCurrencyCode()", "currencyCode")
        .setter("setCurrencyCode($currencyCode)", "currencyCode")
        .getter("getDescription()", "description")
        .setter("setDescription($description)", "description")
        .getter("getDetails()", "details")
        .method("setDetails($details)", set_details)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("details", Value::from(PhpArray::new()))?;
    Ok(Value::Null)
}

/// `setDetails()`.
fn set_details(this: &Value, args: &[Value]) -> Outcome {
    let mut details = args[0].clone();
    if details.is_a("Traversable") {
        details = php::iterator_to_array(&[&details])?;
    }
    this.set("details", details)?;
    Ok(Value::Null)
}
