//! `Payment`.
//!
//! Upstream: payum/core/Payum/Core/Model/Payment.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\Payment";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Model\PaymentInterface",
            r"Payum\Core\Model\DirectDebitPaymentInterface",
            r"Payum\Core\Model\DetailsAwareInterface",
            r"Payum\Core\Model\DetailsAggregateInterface",
            r"Payum\Core\Model\CreditCardPaymentInterface",
        ])
        .property("protected $number")
        .property("protected $description")
        .property("protected $clientEmail")
        .property("protected $clientId")
        .property("protected $totalAmount")
        .property("protected $currencyCode")
        .property("protected $details")
        .property("protected $creditCard")
        .property("protected $bankAccount")
        .method("__construct()", constructor)
        .getter("getNumber()", "number")
        .setter("setNumber($number)", "number")
        .getter("getDescription()", "description")
        .setter("setDescription($description)", "description")
        .getter("getClientEmail()", "clientEmail")
        .setter("setClientEmail($clientEmail)", "clientEmail")
        .getter("getClientId()", "clientId")
        .setter("setClientId($clientId)", "clientId")
        .getter("getTotalAmount()", "totalAmount")
        .setter("setTotalAmount($totalAmount)", "totalAmount")
        .getter("getCurrencyCode()", "currencyCode")
        .setter("setCurrencyCode($currencyCode)", "currencyCode")
        .getter("getDetails()", "details")
        .method("setDetails($details)", set_details)
        .getter("getCreditCard()", "creditCard")
        .setter(
            "setCreditCard(?CreditCardInterface $creditCard = null)",
            "creditCard",
        )
        .getter("getBankAccount()", "bankAccount")
        .setter(
            "setBankAccount(?BankAccountInterface $bankAccount = null)",
            "bankAccount",
        )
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
