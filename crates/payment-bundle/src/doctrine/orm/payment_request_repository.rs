//! `PaymentRequestRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Doctrine/ORM/PaymentRequestRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Doctrine\ORM\PaymentRequestRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Payment\Repository\PaymentRequestRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Payment\Model\PaymentInterface",
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
            r"Sylius\Component\Payment\Model\PaymentRequestInterface",
        ])
        .method(
            "findOneByPaymentId(mixed $hash, mixed $paymentId): ?PaymentRequestInterface",
            find_one_by_payment_id,
        )
        .method(
            "createQueryBuilderForPayment(string $paymentId): QueryBuilder",
            create_query_builder_for_payment,
        )
        .method(
            "duplicateExists(PaymentRequestInterface $paymentRequest): bool",
            duplicate_exists,
        )
        .method(
            "findByPaymentIdAndStates(mixed $paymentId, array $states): array",
            find_by_payment_id_and_states,
        )
        .method(
            "findOneByActionPaymentAndMethod(\
                 string $action, PaymentInterface $payment, PaymentMethodInterface \
                 $paymentMethod): ?PaymentRequestInterface",
            find_one_by_action_payment_and_method,
        )
        .register();
}

/// `findOneByPaymentId()`.
fn find_one_by_payment_id(this: &Value, args: &[Value]) -> Outcome {
    let hash = &args[0];
    let payment_id = &args[1];
    let query_builder = this.call("createQueryBuilder", &[&Value::from("o")])?;
    query_builder
        .call(
            "andWhere",
            &[&query_builder
                .call("expr", &[])?
                .call("eq", &[&Value::from("o.hash"), &Value::from(":hash")])?],
        )?
        .call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "eq",
                &[&Value::from("o.payment"), &Value::from(":paymentId")],
            )?],
        )?
        .call(
            "setParameter",
            &[&Value::from("hash"), hash, &Value::from("uuid")],
        )?
        .call("setParameter", &[&Value::from("paymentId"), payment_id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `createQueryBuilderForPayment()`.
fn create_query_builder_for_payment(this: &Value, args: &[Value]) -> Outcome {
    let payment_id = &args[0];
    let query_builder = this.call("createQueryBuilder", &[&Value::from("o")])?;
    query_builder
        .call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "eq",
                &[&Value::from("o.payment"), &Value::from(":paymentId")],
            )?],
        )?
        .call("setParameter", &[&Value::from("paymentId"), payment_id])?;
    Ok(query_builder)
}

/// `duplicateExists()`.
fn duplicate_exists(this: &Value, args: &[Value]) -> Outcome {
    let payment_request = &args[0];
    let payment_requests = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.payment"), &Value::from("payment")],
        )?
        .call(
            "innerJoin",
            &[&Value::from("o.method"), &Value::from("method")],
        )?
        .call("where", &[&Value::from("o != :paymentRequest")])?
        .call("andWhere", &[&Value::from("o.action = :action")])?
        .call("andWhere", &[&Value::from("o.payment = :payment")])?
        .call("andWhere", &[&Value::from("o.method = :method")])?
        .call(
            "setParameter",
            &[
                &Value::from("paymentRequest"),
                &payment_request.call("getHash", &[])?,
                &Value::from("uuid"),
            ],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("action"),
                &payment_request.call("getAction", &[])?,
            ],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("payment"),
                &payment_request.call("getPayment", &[])?,
            ],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("method"),
                &payment_request.call("getMethod", &[])?,
            ],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    Ok(Value::from(ops::less(
        &Value::from(0),
        &php::count(&[&payment_requests])?,
    )))
}

/// `findByPaymentIdAndStates()`.
fn find_by_payment_id_and_states(this: &Value, args: &[Value]) -> Outcome {
    let payment_id = &args[0];
    let states = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("where", &[&Value::from("o.payment = :paymentId")])?
        .call("andWhere", &[&Value::from("o.state IN (:states)")])?
        .call("setParameter", &[&Value::from("paymentId"), payment_id])?
        .call("setParameter", &[&Value::from("states"), states])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOneByActionPaymentAndMethod()`.
fn find_one_by_action_payment_and_method(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    let payment = &args[1];
    let payment_method = &args[2];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "innerJoin",
            &[&Value::from("o.payment"), &Value::from("payment")],
        )?
        .call(
            "innerJoin",
            &[&Value::from("o.method"), &Value::from("method")],
        )?
        .call("andWhere", &[&Value::from("o.action = :action")])?
        .call("andWhere", &[&Value::from("o.payment = :payment")])?
        .call("andWhere", &[&Value::from("o.method = :method")])?
        .call("setParameter", &[&Value::from("action"), action])?
        .call("setParameter", &[&Value::from("payment"), payment])?
        .call("setParameter", &[&Value::from("method"), payment_method])?
        .call(
            "orderBy",
            &[&Value::from("o.createdAt"), &Value::from("DESC")],
        )?
        .call("setMaxResults", &[&Value::from(1)])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}
