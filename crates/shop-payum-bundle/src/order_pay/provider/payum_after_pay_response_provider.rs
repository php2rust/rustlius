//! `PayumAfterPayResponseProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/OrderPay/Provider/PayumAfterPayResponseProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PayumBundle\OrderPay\Provider\PayumAfterPayResponseProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\OrderPay\Provider\AfterPayResponseProviderInterface",
        ])
        .import(&[
            r"Payum\Core\Payum",
            r"Payum\Core\Security\HttpRequestVerifierInterface",
            r"Sylius\Bundle\CoreBundle\OrderPay\Handler\PaymentStateFlashHandlerInterface",
            r"Sylius\Bundle\PayumBundle\Factory\GetStatusFactoryInterface",
            r"Sylius\Bundle\PayumBundle\Factory\ResolveNextRouteFactoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private Payum $payum")
        .property("private RouterInterface $router")
        .property("private GetStatusFactoryInterface $getStatusRequestFactory")
        .property("private ResolveNextRouteFactoryInterface $resolveNextRouteRequestFactory")
        .property("private PaymentStateFlashHandlerInterface $paymentStatusFlashHandler")
        .method(
            "__construct(\
                 Payum $payum, RouterInterface $router, GetStatusFactoryInterface \
                 $getStatusRequestFactory, ResolveNextRouteFactoryInterface \
                 $resolveNextRouteRequestFactory, PaymentStateFlashHandlerInterface \
                 $paymentStatusFlashHandler)",
            constructor,
        )
        .method("getResponse(Request $request): Response", get_response)
        .method("supports(Request $request): bool", supports)
        .method(
            "private getHttpRequestVerifier(): HttpRequestVerifierInterface",
            get_http_request_verifier,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("payum", args[0].clone())?;
    this.set("router", args[1].clone())?;
    this.set("getStatusRequestFactory", args[2].clone())?;
    this.set("resolveNextRouteRequestFactory", args[3].clone())?;
    this.set("paymentStatusFlashHandler", args[4].clone())?;
    Ok(Value::Null)
}

/// `getResponse()`.
fn get_response(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let token = this
        .call("getHttpRequestVerifier", &[])?
        .call("verify", &[request])?;
    let status = this
        .get("getStatusRequestFactory")?
        .call("createNewWithModel", &[&token])?;
    this.get("payum")?
        .call("getGateway", &[&token.call("getGatewayName", &[])?])?
        .call("execute", &[&status])?;
    let resolve_next_route = this
        .get("resolveNextRouteRequestFactory")?
        .call("createNewWithModel", &[&status.call("getFirstModel", &[])?])?;
    this.get("payum")?
        .call("getGateway", &[&token.call("getGatewayName", &[])?])?
        .call("execute", &[&resolve_next_route])?;
    this.get("paymentStatusFlashHandler")?.call(
        "handle",
        &[request, &php::strval(&status.call("getValue", &[])?)?],
    )?;
    let url = this.get("router")?.call(
        "generate",
        &[
            &resolve_next_route.call("getRouteName", &[])?,
            &resolve_next_route.call("getRouteParameters", &[])?,
        ],
    )?;
    this.call("getHttpRequestVerifier", &[])?
        .call("invalidate", &[&token])?;
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&url],
    )
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let hash = request.get("attributes")?.call(
        "get",
        &[
            &Value::from("payum_token"),
            &request.get("query")?.call(
                "get",
                &[
                    &Value::from("payum_token"),
                    &request
                        .get("request")?
                        .call("get", &[&Value::from("payum_token"), &Value::from(false)])?,
                ],
            )?,
        ],
    )?;
    Ok(Value::from(!same(&Value::from(false), &hash)))
}

/// `getHttpRequestVerifier()`.
fn get_http_request_verifier(this: &Value, _: &[Value]) -> Outcome {
    this.get("payum")?.call("getHttpRequestVerifier", &[])
}
