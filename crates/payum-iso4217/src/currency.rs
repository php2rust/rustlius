//! `Currency`.
//!
//! Upstream: payum/iso4217/Currency.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\ISO4217\Currency";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("protected $name")
        .property("protected $alpha3")
        .property("protected $numeric")
        .property("protected $exp")
        .property("protected $country")
        .method(
            "__construct($name, $alpha3, $numeric, $exp, $country)",
            constructor,
        )
        .getter("getName()", "name")
        .getter("getAlpha3()", "alpha3")
        .getter("getNumeric()", "numeric")
        .getter("getExp()", "exp")
        .getter("getCountry()", "country")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let alpha3 = &args[1];
    let numeric = &args[2];
    let exp = &args[3];
    let country = &args[4];
    this.set("name", name.clone())?;
    this.set("alpha3", alpha3.clone())?;
    this.set("numeric", numeric.clone())?;
    this.set("exp", exp.clone())?;
    this.set("country", country.clone())?;
    Ok(Value::Null)
}
