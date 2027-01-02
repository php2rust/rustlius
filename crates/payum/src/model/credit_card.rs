//! `CreditCard`.
//!
//! Upstream: payum/core/Payum/Core/Model/CreditCard.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Model\CreditCard";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Model\CreditCardInterface"])
        .property("protected $token")
        .property("protected $brand")
        .property("protected $holder")
        .property("protected $securedHolder")
        .property("protected $maskedHolder")
        .property("protected $number")
        .property("protected $securedNumber")
        .property("protected $maskedNumber")
        .property("protected $securityCode")
        .property("protected $securedSecurityCode")
        .property("protected $expireAt")
        .property("protected $securedExpireAt")
        .method("__construct()", constructor)
        .setter("setToken($token)", "token")
        .getter("getToken()", "token")
        .setter("setBrand($brand)", "brand")
        .getter("getBrand()", "brand")
        .method("setHolder($holder)", set_holder)
        .method("getHolder()", get_holder)
        .setter("setMaskedHolder($maskedHolder)", "maskedHolder")
        .getter("getMaskedHolder()", "maskedHolder")
        .method("setNumber($number)", set_number)
        .method("getNumber()", get_number)
        .method("setMaskedNumber($maskedNumber)", set_masked_number)
        .getter("getMaskedNumber()", "maskedNumber")
        .method("setSecurityCode($securityCode)", set_security_code)
        .method("getSecurityCode()", get_security_code)
        .method("getExpireAt()", get_expire_at)
        .method("setExpireAt($date = null)", set_expire_at)
        .method("secure()", secure)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set(
        "securedHolder",
        call_static(
            r"Payum\Core\Security\SensitiveValue",
            "ensureSensitive",
            &[&Value::Null],
        )?,
    )?;
    this.set(
        "securedSecurityCode",
        call_static(
            r"Payum\Core\Security\SensitiveValue",
            "ensureSensitive",
            &[&Value::Null],
        )?,
    )?;
    this.set(
        "securedNumber",
        call_static(
            r"Payum\Core\Security\SensitiveValue",
            "ensureSensitive",
            &[&Value::Null],
        )?,
    )?;
    this.set(
        "securedExpireAt",
        call_static(
            r"Payum\Core\Security\SensitiveValue",
            "ensureSensitive",
            &[&Value::Null],
        )?,
    )?;
    Ok(Value::Null)
}

/// `setHolder()`.
fn set_holder(this: &Value, args: &[Value]) -> Outcome {
    let holder = &args[0];
    this.set(
        "securedHolder",
        call_static(
            r"Payum\Core\Security\SensitiveValue",
            "ensureSensitive",
            &[holder],
        )?,
    )?;
    this.set(
        "maskedHolder",
        call_static(
            r"Payum\Core\Security\Util\Mask",
            "mask",
            &[&this.get("securedHolder")?.call("peek", &[])?],
        )?,
    )?;
    this.set("holder", this.get("securedHolder")?.call("peek", &[])?)?;
    Ok(Value::Null)
}

/// `getHolder()`.
fn get_holder(this: &Value, _: &[Value]) -> Outcome {
    this.get("securedHolder")?.call("peek", &[])
}

/// `setNumber()`.
fn set_number(this: &Value, args: &[Value]) -> Outcome {
    let number = &args[0];
    this.set(
        "securedNumber",
        call_static(
            r"Payum\Core\Security\SensitiveValue",
            "ensureSensitive",
            &[number],
        )?,
    )?;
    this.set(
        "maskedNumber",
        call_static(
            r"Payum\Core\Security\Util\Mask",
            "mask",
            &[&this.get("securedNumber")?.call("peek", &[])?],
        )?,
    )?;
    this.set("number", this.get("securedNumber")?.call("peek", &[])?)?;
    Ok(Value::Null)
}

/// `getNumber()`.
fn get_number(this: &Value, _: &[Value]) -> Outcome {
    this.get("securedNumber")?.call("peek", &[])
}

/// `setMaskedNumber()`.
fn set_masked_number(this: &Value, args: &[Value]) -> Outcome {
    let masked_number = &args[0];
    Ok({
        this.set("maskedNumber", masked_number.clone())?;
        this.get("maskedNumber")?
    })
}

/// `setSecurityCode()`.
fn set_security_code(this: &Value, args: &[Value]) -> Outcome {
    let security_code = &args[0];
    this.set(
        "securedSecurityCode",
        call_static(
            r"Payum\Core\Security\SensitiveValue",
            "ensureSensitive",
            &[security_code],
        )?,
    )?;
    this.set(
        "securityCode",
        this.get("securedSecurityCode")?.call("peek", &[])?,
    )?;
    Ok(Value::Null)
}

/// `getSecurityCode()`.
fn get_security_code(this: &Value, _: &[Value]) -> Outcome {
    this.get("securedSecurityCode")?.call("peek", &[])
}

/// `getExpireAt()`.
fn get_expire_at(this: &Value, _: &[Value]) -> Outcome {
    this.get("securedExpireAt")?.call("peek", &[])
}

/// `setExpireAt()`.
fn set_expire_at(this: &Value, args: &[Value]) -> Outcome {
    let mut date = args[0].clone();
    date = call_static(
        r"Payum\Core\Security\SensitiveValue",
        "ensureSensitive",
        &[&date],
    )?;
    if loose(
        &Value::from(false),
        &Value::from(date.call("peek", &[])?.is_null() || date.call("peek", &[])?.is_a("DateTime")),
    ) {
        return Err(php::exception(
            r"Payum\Core\Exception\InvalidArgumentException",
            &[&Value::from(
                "The date argument must be either instance of DateTime or null",
            )],
        )?);
    }
    this.set("securedExpireAt", date.clone())?;
    this.set("expireAt", this.get("securedExpireAt")?.call("peek", &[])?)?;
    Ok(Value::Null)
}

/// `secure()`.
fn secure(this: &Value, _: &[Value]) -> Outcome {
    this.set("securityCode", Value::Null)?;
    this.set("expireAt", this.get("securityCode")?)?;
    this.set("number", this.get("expireAt")?)?;
    this.set("holder", this.get("number")?)?;
    Ok(Value::Null)
}
