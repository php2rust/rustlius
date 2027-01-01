//! `BankAccount`.
//!
//! Upstream: payum/core/Payum/Core/Model/BankAccount.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\BankAccount";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Model\BankAccountInterface"])
        .property("private $holder")
        .property("private $number")
        .property("private $bankCode")
        .property("private $bankCountryCode")
        .property("private $iban")
        .property("private $bic")
        .getter("getHolder()", "holder")
        .setter("setHolder($holder)", "holder")
        .getter("getNumber()", "number")
        .setter("setNumber($number)", "number")
        .getter("getBankCode()", "bankCode")
        .setter("setBankCode($bankCode)", "bankCode")
        .getter("getBankCountryCode()", "bankCountryCode")
        .setter("setBankCountryCode($bankCountryCode)", "bankCountryCode")
        .getter("getIban()", "iban")
        .setter("setIban($iban)", "iban")
        .getter("getBic()", "bic")
        .setter("setBic($bic)", "bic")
        .register();
}
