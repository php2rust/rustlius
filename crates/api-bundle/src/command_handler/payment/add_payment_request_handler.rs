//! `AddPaymentRequestHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Payment/AddPaymentRequestHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Payment\AddPaymentRequestHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Payment\AddPaymentRequest",
            r"Sylius\Bundle\ApiBundle\Context\UserContextInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\DefaultActionProviderInterface",
            r"Sylius\Bundle\PaymentBundle\Provider\DefaultPayloadProviderInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\PaymentInterface",
            r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface",
            r"Sylius\Component\Core\Repository\PaymentRepositoryInterface",
            r"Sylius\Component\Payment\Factory\PaymentRequestFactoryInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
            r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface",
            r"Sylius\Component\Payment\Resolver\PaymentMethodsResolverInterface",
            r"Symfony\Component\Security\Core\User\UserInterface",
        ])
        .property("private PaymentMethodRepositoryInterface $paymentMethodRepository")
        .property("private PaymentRepositoryInterface $paymentRepository")
        .property("private PaymentRequestFactoryInterface $paymentRequestFactory")
        .property("private PaymentRequestRepositoryInterface $paymentRequestRepository")
        .property("private DefaultActionProviderInterface $defaultActionProvider")
        .property("private DefaultPayloadProviderInterface $defaultPayloadProvider")
        .property("private ?UserContextInterface $userContext")
        .property("private ?PaymentMethodsResolverInterface $paymentMethodsResolver")
        .method(
            "__construct(\
                 PaymentMethodRepositoryInterface $paymentMethodRepository, \
                 PaymentRepositoryInterface $paymentRepository, PaymentRequestFactoryInterface \
                 $paymentRequestFactory, PaymentRequestRepositoryInterface \
                 $paymentRequestRepository, DefaultActionProviderInterface \
                 $defaultActionProvider, DefaultPayloadProviderInterface \
                 $defaultPayloadProvider, ?UserContextInterface $userContext = null, \
                 ?PaymentMethodsResolverInterface $paymentMethodsResolver = null)",
            constructor,
        )
        .method(
            "__invoke(AddPaymentRequest $addPaymentRequest): PaymentRequestInterface",
            invoke,
        )
        .method(
            "private createPaymentRequest(\
                 AddPaymentRequest $addPaymentRequest): PaymentRequestInterface",
            create_payment_request,
        )
        .method(
            "private isAccessibleByCurrentUser(\
                 PaymentInterface $payment, ?UserInterface $user): bool",
            is_accessible_by_current_user,
        )
        .method(
            "private isGuestOrder(OrderInterface $order): bool",
            is_guest_order,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodRepository", args[0].clone())?;
    this.set("paymentRepository", args[1].clone())?;
    this.set("paymentRequestFactory", args[2].clone())?;
    this.set("paymentRequestRepository", args[3].clone())?;
    this.set("defaultActionProvider", args[4].clone())?;
    this.set("defaultPayloadProvider", args[5].clone())?;
    this.set("userContext", args[6].clone())?;
    this.set("paymentMethodsResolver", args[7].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let add_payment_request = &args[0];
    let payment_request = this.call("createPaymentRequest", &[add_payment_request])?;
    this.get("paymentRequestRepository")?
        .call("add", &[&payment_request])?;
    Ok(payment_request)
}

/// `createPaymentRequest()`.
fn create_payment_request(this: &Value, args: &[Value]) -> Outcome {
    let add_payment_request = &args[0];
    let payment = this.get("paymentRepository")?.call(
        "findOneByOrderToken",
        &[
            &add_payment_request.get("paymentId")?,
            &add_payment_request.get("orderTokenValue")?,
        ],
    )?;
    if payment.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\PaymentNotFoundException",
            &[],
        )?);
    }
    if !this.get("userContext")?.is_null()
        && !this
            .call(
                "isAccessibleByCurrentUser",
                &[&payment, &this.get("userContext")?.call("getUser", &[])?],
            )?
            .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\PaymentNotFoundException",
            &[],
        )?);
    }
    let payment_method = this.get("paymentMethodRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => add_payment_request.get("paymentMethodCode")?],
        )],
    )?;
    if payment_method.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\PaymentMethodNotFoundException",
            &[],
        )?);
    }
    if !this.get("paymentMethodsResolver")?.is_null()
        && !php::in_array(&[
            &payment_method,
            &this
                .get("paymentMethodsResolver")?
                .call("getSupportedMethods", &[&payment])?,
            &Value::from(true),
        ])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\PaymentMethodNotFoundException",
            &[],
        )?);
    }
    let payment_request = this
        .get("paymentRequestFactory")?
        .call("create", &[&payment, &payment_method])?;
    payment_request.call(
        "setAction",
        &[&match add_payment_request.get("action")? {
            Value::Null => this
                .get("defaultActionProvider")?
                .call("getAction", &[&payment_request])?,
            value => value,
        }],
    )?;
    payment_request.call(
        "setPayload",
        &[&match add_payment_request.get("payload")? {
            Value::Null => this
                .get("defaultPayloadProvider")?
                .call("getPayload", &[&payment_request])?,
            value => value,
        }],
    )?;
    Ok(payment_request)
}

/// `isAccessibleByCurrentUser()`.
fn is_accessible_by_current_user(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let user = &args[1];
    let order = payment.call("getOrder", &[])?;
    if !order.is_a(r"Sylius\Component\Core\Model\OrderInterface") {
        return Ok(Value::from(false));
    }
    if user.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
        let customer = user.call("getCustomer", &[])?;
        return Ok(Value::from(
            customer.is_a(r"Sylius\Component\Core\Model\CustomerInterface")
                && same(&order.call("getCustomer", &[])?, &customer),
        ));
    }
    this.call("isGuestOrder", &[&order])
}

/// `isGuestOrder()`.
fn is_guest_order(_: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    let customer = order.call("getCustomer", &[])?;
    Ok(Value::from(
        customer.is_null()
            || customer.call("getUser", &[])?.is_null()
            || order.call("isCreatedByGuest", &[])?.is_truthy(),
    ))
}
