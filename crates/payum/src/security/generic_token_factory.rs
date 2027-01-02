//! `GenericTokenFactory`.
//!
//! Upstream: payum/core/Payum/Core/Security/GenericTokenFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Security\GenericTokenFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Security\GenericTokenFactoryInterface",
            r"Payum\Core\Security\TokenFactoryInterface",
        ])
        .property("protected $tokenFactory")
        .property("protected $paths")
        .method(
            "__construct(TokenFactoryInterface $tokenFactory, array $paths)",
            constructor,
        )
        .method(
            "createToken(\
                 $gatewayName, $model, $targetPath, array $targetParameters = [], $afterPath = \
                 null, array $afterParameters = [])",
            create_token,
        )
        .method(
            "createCaptureToken($gatewayName, $model, $afterPath, array $afterParameters = [])",
            create_capture_token,
        )
        .method(
            "createAuthorizeToken($gatewayName, $model, $afterPath, array $afterParameters = [])",
            create_authorize_token,
        )
        .method(
            "createRefundToken(\
                 $gatewayName, $model, $afterPath = null, array $afterParameters = [])",
            create_refund_token,
        )
        .method(
            "createCancelToken(\
                 $gatewayName, $model, $afterPath = null, array $afterParameters = [])",
            create_cancel_token,
        )
        .method(
            "createPayoutToken($gatewayName, $model, $afterPath, array $afterParameters = [])",
            create_payout_token,
        )
        .method(
            "createNotifyToken($gatewayName, $model = null)",
            create_notify_token,
        )
        .method("protected getPath($name)", get_path)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let token_factory = &args[0];
    let paths = &args[1];
    this.set("tokenFactory", token_factory.clone())?;
    this.set("paths", paths.clone())?;
    Ok(Value::Null)
}

/// `createToken()`.
fn create_token(this: &Value, args: &[Value]) -> Outcome {
    let gateway_name = &args[0];
    let model = &args[1];
    let target_path = &args[2];
    let target_parameters = &args[3];
    let after_path = &args[4];
    let after_parameters = &args[5];
    this.get("tokenFactory")?.call(
        "createToken",
        &[
            gateway_name,
            model,
            target_path,
            target_parameters,
            after_path,
            after_parameters,
        ],
    )
}

/// `createCaptureToken()`.
fn create_capture_token(this: &Value, args: &[Value]) -> Outcome {
    let gateway_name = &args[0];
    let model = &args[1];
    let after_path = &args[2];
    let after_parameters = &args[3];
    let capture_path = this.call("getPath", &[&Value::from("capture")])?;
    let after_token = this.call(
        "createToken",
        &[gateway_name, model, after_path, after_parameters],
    )?;
    this.call(
        "createToken",
        &[
            gateway_name,
            model,
            &capture_path,
            &Value::from(PhpArray::new()),
            &after_token.call("getTargetUrl", &[])?,
        ],
    )
}

/// `createAuthorizeToken()`.
fn create_authorize_token(this: &Value, args: &[Value]) -> Outcome {
    let gateway_name = &args[0];
    let model = &args[1];
    let after_path = &args[2];
    let after_parameters = &args[3];
    let authorize_path = this.call("getPath", &[&Value::from("authorize")])?;
    let after_token = this.call(
        "createToken",
        &[gateway_name, model, after_path, after_parameters],
    )?;
    this.call(
        "createToken",
        &[
            gateway_name,
            model,
            &authorize_path,
            &Value::from(PhpArray::new()),
            &after_token.call("getTargetUrl", &[])?,
        ],
    )
}

/// `createRefundToken()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn create_refund_token(this: &Value, args: &[Value]) -> Outcome {
    let gateway_name = &args[0];
    let model = &args[1];
    let after_path = &args[2];
    let after_parameters = &args[3];
    let refund_path = this.call("getPath", &[&Value::from("refund")])?;
    let mut after_url = Value::Null;
    if after_path.is_truthy() {
        after_url = this
            .call(
                "createToken",
                &[gateway_name, model, after_path, after_parameters],
            )?
            .call("getTargetUrl", &[])?;
    }
    this.call(
        "createToken",
        &[
            gateway_name,
            model,
            &refund_path,
            &Value::from(PhpArray::new()),
            &after_url,
        ],
    )
}

/// `createCancelToken()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn create_cancel_token(this: &Value, args: &[Value]) -> Outcome {
    let gateway_name = &args[0];
    let model = &args[1];
    let after_path = &args[2];
    let after_parameters = &args[3];
    let cancel_path = this.call("getPath", &[&Value::from("cancel")])?;
    let mut after_url = Value::Null;
    if after_path.is_truthy() {
        after_url = this
            .call(
                "createToken",
                &[gateway_name, model, after_path, after_parameters],
            )?
            .call("getTargetUrl", &[])?;
    }
    this.call(
        "createToken",
        &[
            gateway_name,
            model,
            &cancel_path,
            &Value::from(PhpArray::new()),
            &after_url,
        ],
    )
}

/// `createPayoutToken()`.
fn create_payout_token(this: &Value, args: &[Value]) -> Outcome {
    let gateway_name = &args[0];
    let model = &args[1];
    let after_path = &args[2];
    let after_parameters = &args[3];
    let capture_path = this.call("getPath", &[&Value::from("payout")])?;
    let after_token = this.call(
        "createToken",
        &[gateway_name, model, after_path, after_parameters],
    )?;
    this.call(
        "createToken",
        &[
            gateway_name,
            model,
            &capture_path,
            &Value::from(PhpArray::new()),
            &after_token.call("getTargetUrl", &[])?,
        ],
    )
}

/// `createNotifyToken()`.
fn create_notify_token(this: &Value, args: &[Value]) -> Outcome {
    let gateway_name = &args[0];
    let model = &args[1];
    this.call(
        "createToken",
        &[
            gateway_name,
            model,
            &this.call("getPath", &[&Value::from("notify")])?,
        ],
    )
}

/// `getPath()`.
fn get_path(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !this.get("paths")?.item(name)?.is_truthy() {
        return Err(php::exception(
            r"Payum\Core\Exception\LogicException",
            &[&php::sprintf(&[
                &Value::from("The path \"%s\" is not found. Possible paths are %s"),
                name,
                &php::implode(&[
                    &Value::from(", "),
                    &php::array_keys(&[&this.get("paths")?])?,
                ])?,
            ])?],
        )?);
    }
    this.get("paths")?.item(name)
}
