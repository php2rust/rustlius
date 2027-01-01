//! `OrderRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/OrderRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\OrderRepository";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\OrderBundle\Doctrine\ORM\OrderRepository")
        .implements(&[r"Sylius\Component\Core\Repository\OrderRepositoryInterface"])
        .import(&[
            "DateTimeInterface",
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\ORM\Mapping\ClassMetadata",
            r"Doctrine\ORM\QueryBuilder",
            r"SyliusLabs\AssociationHydrator\AssociationHydrator",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Model\PromotionCouponInterface",
        ])
        .property("protected AssociationHydrator $associationHydrator")
        .method(
            "__construct(EntityManagerInterface $entityManager, ClassMetadata $class)",
            constructor,
        )
        .method(
            "createListQueryBuilder(): QueryBuilder",
            create_list_query_builder,
        )
        .method(
            "createCriteriaAwareSearchListQueryBuilder(?array $criteria): QueryBuilder",
            create_criteria_aware_search_list_query_builder,
        )
        .method(
            "createByCustomerIdCriteriaAwareQueryBuilder(\
                 ?array $criteria, string $customerId): QueryBuilder",
            create_by_customer_id_criteria_aware_query_builder,
        )
        .method(
            "createByCustomerAndChannelIdQueryBuilder(\
                 mixed $customerId, mixed $channelId): QueryBuilder",
            create_by_customer_and_channel_id_query_builder,
        )
        .method(
            "findOrderById(mixed $id): ?OrderInterface",
            find_order_by_id,
        )
        .method(
            "findByCustomer(CustomerInterface $customer): array",
            find_by_customer,
        )
        .method(
            "findForCustomerStatistics(CustomerInterface $customer): array",
            find_for_customer_statistics,
        )
        .method(
            "findOneForPayment(mixed $id): ?OrderInterface",
            find_one_for_payment,
        )
        .method(
            "countByCustomerAndCoupon(\
                 CustomerInterface $customer, PromotionCouponInterface $coupon): int",
            count_by_customer_and_coupon,
        )
        .method(
            "countByCustomerAndCouponSince(\
                 CustomerInterface $customer, PromotionCouponInterface $coupon, \
                 ?DateTimeInterface $since): int",
            count_by_customer_and_coupon_since,
        )
        .method(
            "countByCustomer(CustomerInterface $customer): int",
            count_by_customer,
        )
        .method(
            "findOneByNumberAndCustomer(\
                 string $number, CustomerInterface $customer): ?OrderInterface",
            find_one_by_number_and_customer,
        )
        .method(
            "findCartByChannel(mixed $id, ChannelInterface $channel): ?OrderInterface",
            find_cart_by_channel,
        )
        .method(
            "findLatestCartByChannelAndCustomer(\
                 ChannelInterface $channel, CustomerInterface $customer): ?OrderInterface",
            find_latest_cart_by_channel_and_customer,
        )
        .method(
            "findLatestNotEmptyCartByChannelAndCustomer(\
                 ChannelInterface $channel, CustomerInterface $customer): ?OrderInterface",
            find_latest_not_empty_cart_by_channel_and_customer,
        )
        .method(
            "getTotalSalesForChannel(ChannelInterface $channel): int",
            get_total_sales_for_channel,
        )
        .method(
            "getTotalPaidSalesForChannel(ChannelInterface $channel): int",
            get_total_paid_sales_for_channel,
        )
        .method(
            "getTotalPaidSalesForChannelInPeriod(\
                 ChannelInterface $channel, DateTimeInterface $startDate, DateTimeInterface \
                 $endDate): int",
            get_total_paid_sales_for_channel_in_period,
        )
        .method(
            "getGroupedTotalPaidSalesForChannelInPeriod(\
                 ChannelInterface $channel, DateTimeInterface $startDate, DateTimeInterface \
                 $endDate, array $groupBy): array",
            get_grouped_total_paid_sales_for_channel_in_period,
        )
        .method(
            "countGroupedPaidForChannelInPeriod(\
                 ChannelInterface $channel, DateTimeInterface $startDate, DateTimeInterface \
                 $endDate, array $groupBy): array",
            count_grouped_paid_for_channel_in_period,
        )
        .method(
            "countFulfilledByChannel(ChannelInterface $channel): int",
            count_fulfilled_by_channel,
        )
        .method(
            "countPaidByChannel(ChannelInterface $channel): int",
            count_paid_by_channel,
        )
        .method(
            "countPaidForChannelInPeriod(\
                 ChannelInterface $channel, DateTimeInterface $startDate, DateTimeInterface \
                 $endDate): int",
            count_paid_for_channel_in_period,
        )
        .method(
            "findLatestInChannel(int $count, ChannelInterface $channel): array",
            find_latest_in_channel,
        )
        .method(
            "findOrdersUnpaidSince(DateTimeInterface $terminalDate, ?int $limit = null): array",
            find_orders_unpaid_since,
        )
        .method(
            "findCartForSummary(mixed $id): ?OrderInterface",
            find_cart_for_summary,
        )
        .method(
            "findCartForAddressing(mixed $id): ?OrderInterface",
            find_cart_for_addressing,
        )
        .method(
            "findCartForSelectingShipping(mixed $id): ?OrderInterface",
            find_cart_for_selecting_shipping,
        )
        .method(
            "findCartForSelectingPayment(mixed $id): ?OrderInterface",
            find_cart_for_selecting_payment,
        )
        .method(
            "findCartByTokenValue(\
                 string $tokenValue): ?\\Sylius\\Component\\Order\\Model\\OrderInterface",
            find_cart_by_token_value,
        )
        .method(
            "findCartByTokenValueAndChannel(\
                 string $tokenValue, ChannelInterface $channel): \
                 ?\\Sylius\\Component\\Order\\Model\\OrderInterface",
            find_cart_by_token_value_and_channel,
        )
        .method(
            "findOneWithCompletedCheckout(string $tokenValue): ?OrderInterface",
            find_one_with_completed_checkout,
        )
        .method(
            "protected createPaidOrdersInChannelPlacedWithinDateRangeQueryBuilder(\
                 ChannelInterface $channel, DateTimeInterface $startDate, DateTimeInterface \
                 $endDate): QueryBuilder",
            create_paid_orders_in_channel_placed_within_date_range_query_builder,
        )
        .method(
            "countNewByChannel(ChannelInterface $channel): int",
            count_new_by_channel,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let entity_manager = &args[0];
    let class = &args[1];
    this.call_of(
        r"Sylius\Bundle\OrderBundle\Doctrine\ORM\OrderRepository",
        "__construct",
        &[entity_manager, class],
    )?;
    this.set(
        "associationHydrator",
        construct(
            r"SyliusLabs\AssociationHydrator\AssociationHydrator",
            &[entity_manager, class],
        )?,
    )?;
    Ok(Value::Null)
}

/// `createListQueryBuilder()`.
fn create_list_query_builder(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("customer")])?
        .call(
            "leftJoin",
            &[&Value::from("o.customer"), &Value::from("customer")],
        )?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )
}

/// `createCriteriaAwareSearchListQueryBuilder()`.
fn create_criteria_aware_search_list_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    if criteria.is_null() {
        return this.call("createListQueryBuilder", &[]);
    }
    let has_product_criteria = Value::from(!same(
        &Value::from(""),
        &match criteria.item(&Value::from("product"))? {
            Value::Null => "".into(),
            value => value,
        },
    ));
    let has_variant_criteria = Value::from(!same(
        &Value::from(""),
        &match criteria.item(&Value::from("variant"))? {
            Value::Null => "".into(),
            value => value,
        },
    ));
    let query_builder = this.call("createListQueryBuilder", &[])?;
    if has_variant_criteria.is_truthy() || has_product_criteria.is_truthy() {
        query_builder
            .call("leftJoin", &[&Value::from("o.items"), &Value::from("item")])?
            .call(
                "leftJoin",
                &[&Value::from("item.variant"), &Value::from("variant")],
            )?;
    }
    if has_product_criteria.is_truthy() {
        query_builder.call(
            "leftJoin",
            &[&Value::from("variant.product"), &Value::from("product")],
        )?;
    }
    Ok(query_builder)
}

/// `createByCustomerIdCriteriaAwareQueryBuilder()`.
fn create_by_customer_id_criteria_aware_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    let customer_id = &args[1];
    let query_builder = this.call("createCriteriaAwareSearchListQueryBuilder", &[criteria])?;
    query_builder
        .call("andWhere", &[&Value::from("o.customer = :customerId")])?
        .call("setParameter", &[&Value::from("customerId"), customer_id])
}

/// `createByCustomerAndChannelIdQueryBuilder()`.
fn create_by_customer_and_channel_id_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let customer_id = &args[0];
    let channel_id = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.customer = :customerId")])?
        .call("andWhere", &[&Value::from("o.channel = :channelId")])?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call("setParameter", &[&Value::from("customerId"), customer_id])?
        .call("setParameter", &[&Value::from("channelId"), channel_id])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )
}

/// `findOrderById()`.
fn find_order_by_id(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findByCustomer()`.
fn find_by_customer(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    this.call(
        "createByCustomerIdCriteriaAwareQueryBuilder",
        &[&Value::Null, &php::strval(&customer.call("getId", &[])?)?],
    )?
    .call("getQuery", &[])?
    .call("getResult", &[])
}

/// `findForCustomerStatistics()`.
fn find_for_customer_statistics(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.customer = :customerId")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call(
            "setParameter",
            &[&Value::from("customerId"), &customer.call("getId", &[])?],
        )?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("fulfilled")],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOneForPayment()`.
fn find_one_for_payment(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("payments")])?
        .call("addSelect", &[&Value::from("paymentMethods")])?
        .call(
            "leftJoin",
            &[&Value::from("o.payments"), &Value::from("payments")],
        )?
        .call(
            "leftJoin",
            &[
                &Value::from("payments.method"),
                &Value::from("paymentMethods"),
            ],
        )?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `countByCustomerAndCoupon()`.
fn count_by_customer_and_coupon(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    let coupon = &args[1];
    php::trigger_deprecation(&[
        &Value::from("sylius/core-bundle"),
        &Value::from("2.3"),
        &Value::from(
            "The \"%s()\" method is deprecated since Sylius 2.3 and will be removed in \
                 Sylius 3.0. Use countByCustomerAndCouponSince() instead.",
        ),
        &Value::from(
            r"Sylius\Bundle\CoreBundle\Doctrine\ORM\OrderRepository::countByCustomerAndCoupon",
        ),
    ])?;
    let mut states = Value::from(php_array!["cart"]);
    if coupon
        .call("isReusableFromCancelledOrders", &[])?
        .is_truthy()
    {
        php::assign(&mut states, &[None], "cancelled".into())?;
    }
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("andWhere", &[&Value::from("o.customer = :customer")])?
            .call("andWhere", &[&Value::from("o.promotionCoupon = :coupon")])?
            .call("andWhere", &[&Value::from("o.state NOT IN (:states)")])?
            .call("setParameter", &[&Value::from("customer"), customer])?
            .call("setParameter", &[&Value::from("coupon"), coupon])?
            .call("setParameter", &[&Value::from("states"), &states])?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `countByCustomerAndCouponSince()`.
fn count_by_customer_and_coupon_since(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    let coupon = &args[1];
    let since = &args[2];
    let mut states = Value::from(php_array!["cart"]);
    if coupon
        .call("isReusableFromCancelledOrders", &[])?
        .is_truthy()
    {
        php::assign(&mut states, &[None], "cancelled".into())?;
    }
    let qb = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("COUNT(o.id)")])?
        .call("andWhere", &[&Value::from("o.customer = :customer")])?
        .call("andWhere", &[&Value::from("o.promotionCoupon = :coupon")])?
        .call("andWhere", &[&Value::from("o.state NOT IN (:states)")])?
        .call("setParameter", &[&Value::from("customer"), customer])?
        .call("setParameter", &[&Value::from("coupon"), coupon])?
        .call("setParameter", &[&Value::from("states"), &states])?;
    if !since.is_null() {
        qb.call(
            "andWhere",
            &[&Value::from("o.checkoutCompletedAt >= :since")],
        )?
        .call("setParameter", &[&Value::from("since"), since])?;
    }
    Ok(php::intval(
        &qb.call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `countByCustomer()`.
fn count_by_customer(this: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("andWhere", &[&Value::from("o.customer = :customer")])?
            .call("andWhere", &[&Value::from("o.state NOT IN (:states)")])?
            .call("setParameter", &[&Value::from("customer"), customer])?
            .call(
                "setParameter",
                &[
                    &Value::from("states"),
                    &Value::from(php_array!["cart", "cancelled"]),
                ],
            )?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `findOneByNumberAndCustomer()`.
fn find_one_by_number_and_customer(this: &Value, args: &[Value]) -> Outcome {
    let number = &args[0];
    let customer = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.customer = :customer")])?
        .call("andWhere", &[&Value::from("o.number = :number")])?
        .call("setParameter", &[&Value::from("customer"), customer])?
        .call("setParameter", &[&Value::from("number"), number])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findCartByChannel()`.
fn find_cart_by_channel(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let channel = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("andWhere", &[&Value::from("o.channel = :channel")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findLatestCartByChannelAndCustomer()`.
fn find_latest_cart_by_channel_and_customer(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let customer = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("andWhere", &[&Value::from("o.channel = :channel")])?
        .call("andWhere", &[&Value::from("o.customer = :customer")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("setParameter", &[&Value::from("customer"), customer])?
        .call(
            "addOrderBy",
            &[&Value::from("o.createdAt"), &Value::from("DESC")],
        )?
        .call("setMaxResults", &[&Value::from(1)])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findLatestNotEmptyCartByChannelAndCustomer()`.
fn find_latest_not_empty_cart_by_channel_and_customer(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let customer = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("andWhere", &[&Value::from("o.channel = :channel")])?
        .call("andWhere", &[&Value::from("o.customer = :customer")])?
        .call("andWhere", &[&Value::from("o.items IS NOT EMPTY")])?
        .call(
            "andWhere",
            &[&Value::from("o.createdByGuest = :createdByGuest")],
        )?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("setParameter", &[&Value::from("customer"), customer])?
        .call(
            "setParameter",
            &[&Value::from("createdByGuest"), &Value::from(false)],
        )?
        .call(
            "addOrderBy",
            &[&Value::from("o.createdAt"), &Value::from("DESC")],
        )?
        .call("setMaxResults", &[&Value::from(1)])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `getTotalSalesForChannel()`.
fn get_total_sales_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("SUM(o.total)")])?
            .call("andWhere", &[&Value::from("o.channel = :channel")])?
            .call("andWhere", &[&Value::from("o.state = :state")])?
            .call("setParameter", &[&Value::from("channel"), channel])?
            .call(
                "setParameter",
                &[&Value::from("state"), &Value::from("fulfilled")],
            )?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `getTotalPaidSalesForChannel()`.
fn get_total_paid_sales_for_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("SUM(o.total)")])?
            .call("andWhere", &[&Value::from("o.channel = :channel")])?
            .call("andWhere", &[&Value::from("o.paymentState = :state")])?
            .call("setParameter", &[&Value::from("channel"), channel])?
            .call(
                "setParameter",
                &[&Value::from("state"), &Value::from("paid")],
            )?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `getTotalPaidSalesForChannelInPeriod()`.
fn get_total_paid_sales_for_channel_in_period(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let start_date = &args[1];
    let end_date = &args[2];
    Ok(php::intval(
        &this
            .call(
                "createPaidOrdersInChannelPlacedWithinDateRangeQueryBuilder",
                &[channel, start_date, end_date],
            )?
            .call("select", &[&Value::from("SUM(o.total)")])?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `getGroupedTotalPaidSalesForChannelInPeriod()`.
fn get_grouped_total_paid_sales_for_channel_in_period(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let start_date = &args[1];
    let end_date = &args[2];
    let group_by = &args[3];
    let query_builder = this.call(
        "createPaidOrdersInChannelPlacedWithinDateRangeQueryBuilder",
        &[channel, start_date, end_date],
    )?;
    query_builder.call("select", &[&Value::from("SUM(o.total) AS total")])?;
    for (name, select) in group_by.pairs()? {
        query_builder
            .call("addSelect", &[&select])?
            .call("addGroupBy", &[&name])?;
    }
    query_builder
        .call("getQuery", &[])?
        .call("getArrayResult", &[])
}

/// `countGroupedPaidForChannelInPeriod()`.
fn count_grouped_paid_for_channel_in_period(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let start_date = &args[1];
    let end_date = &args[2];
    let group_by = &args[3];
    let query_builder = this.call(
        "createPaidOrdersInChannelPlacedWithinDateRangeQueryBuilder",
        &[channel, start_date, end_date],
    )?;
    query_builder.call("select", &[&Value::from("COUNT(o) AS paid_orders_count")])?;
    for (name, select) in group_by.pairs()? {
        query_builder
            .call("addSelect", &[&select])?
            .call("addGroupBy", &[&name])?;
    }
    query_builder
        .call("getQuery", &[])?
        .call("getArrayResult", &[])
}

/// `countFulfilledByChannel()`.
fn count_fulfilled_by_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("andWhere", &[&Value::from("o.channel = :channel")])?
            .call("andWhere", &[&Value::from("o.state = :state")])?
            .call("setParameter", &[&Value::from("channel"), channel])?
            .call(
                "setParameter",
                &[&Value::from("state"), &Value::from("fulfilled")],
            )?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `countPaidByChannel()`.
fn count_paid_by_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("andWhere", &[&Value::from("o.channel = :channel")])?
            .call("andWhere", &[&Value::from("o.paymentState = :state")])?
            .call("setParameter", &[&Value::from("channel"), channel])?
            .call(
                "setParameter",
                &[&Value::from("state"), &Value::from("paid")],
            )?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `countPaidForChannelInPeriod()`.
fn count_paid_for_channel_in_period(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let start_date = &args[1];
    let end_date = &args[2];
    Ok(php::intval(
        &this
            .call("createQueryBuilder", &[&Value::from("o")])?
            .call("select", &[&Value::from("COUNT(o.id)")])?
            .call("andWhere", &[&Value::from("o.channel = :channel")])?
            .call("andWhere", &[&Value::from("o.paymentState = :state")])?
            .call(
                "andWhere",
                &[&Value::from("o.checkoutCompletedAt >= :startDate")],
            )?
            .call(
                "andWhere",
                &[&Value::from("o.checkoutCompletedAt <= :endDate")],
            )?
            .call("setParameter", &[&Value::from("channel"), channel])?
            .call(
                "setParameter",
                &[&Value::from("state"), &Value::from("paid")],
            )?
            .call("setParameter", &[&Value::from("startDate"), start_date])?
            .call("setParameter", &[&Value::from("endDate"), end_date])?
            .call("getQuery", &[])?
            .call("getSingleScalarResult", &[])?,
    ))
}

/// `findLatestInChannel()`.
fn find_latest_in_channel(this: &Value, args: &[Value]) -> Outcome {
    let count = &args[0];
    let channel = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.channel = :channel")])?
        .call("andWhere", &[&Value::from("o.state != :state")])?
        .call(
            "addOrderBy",
            &[&Value::from("o.checkoutCompletedAt"), &Value::from("DESC")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setMaxResults", &[count])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `findOrdersUnpaidSince()`.
fn find_orders_unpaid_since(this: &Value, args: &[Value]) -> Outcome {
    let terminal_date = &args[0];
    let limit = &args[1];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("where", &[&Value::from("o.checkoutState = :checkoutState")])?
        .call(
            "andWhere",
            &[&Value::from("o.paymentState = :paymentState")],
        )?
        .call("andWhere", &[&Value::from("o.state = :orderState")])?
        .call(
            "andWhere",
            &[&Value::from("o.checkoutCompletedAt < :terminalDate")],
        )?
        .call(
            "setParameter",
            &[&Value::from("checkoutState"), &Value::from("completed")],
        )?
        .call(
            "setParameter",
            &[
                &Value::from("paymentState"),
                &Value::from("awaiting_payment"),
            ],
        )?
        .call(
            "setParameter",
            &[&Value::from("orderState"), &Value::from("new")],
        )?
        .call(
            "setParameter",
            &[&Value::from("terminalDate"), terminal_date],
        )?;
    if !limit.is_null() {
        assert::positive_integer(&[limit])?;
        query_builder.call("setMaxResults", &[limit])?;
    }
    query_builder.call("getQuery", &[])?.call("getResult", &[])
}

/// `findCartForSummary()`.
fn find_cart_for_summary(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let order = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[
            &order,
            &Value::from(php_array![
                "adjustments",
                "items",
                "items.adjustments",
                "items.units",
                "items.units.adjustments",
                "items.variant",
                "items.variant.optionValues",
                "items.variant.optionValues.translations",
                "items.variant.product",
                "items.variant.product.translations",
                "items.variant.product.images",
                "items.variant.product.options",
                "items.variant.product.options.translations"
            ]),
        ],
    )?;
    Ok(order)
}

/// `findCartForAddressing()`.
fn find_cart_for_addressing(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let order = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[
            &order,
            &Value::from(php_array![
                "items",
                "items.variant",
                "items.variant.product",
                "items.variant.product.translations"
            ]),
        ],
    )?;
    Ok(order)
}

/// `findCartForSelectingShipping()`.
fn find_cart_for_selecting_shipping(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let order = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[
            &order,
            &Value::from(php_array![
                "items",
                "items.variant",
                "items.variant.product",
                "items.variant.product.translations"
            ]),
        ],
    )?;
    Ok(order)
}

/// `findCartForSelectingPayment()`.
fn find_cart_for_selecting_payment(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    let order = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.id = :id")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("setParameter", &[&Value::from("id"), id])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[
            &order,
            &Value::from(php_array![
                "items",
                "items.variant",
                "items.variant.product",
                "items.variant.product.translations"
            ]),
        ],
    )?;
    Ok(order)
}

/// `findCartByTokenValue()`.
fn find_cart_by_token_value(this: &Value, args: &[Value]) -> Outcome {
    let token_value = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("andWhere", &[&Value::from("o.tokenValue = :tokenValue")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("tokenValue"), token_value])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findCartByTokenValueAndChannel()`.
fn find_cart_by_token_value_and_channel(this: &Value, args: &[Value]) -> Outcome {
    let token_value = &args[0];
    let channel = &args[1];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("andWhere", &[&Value::from("o.tokenValue = :tokenValue")])?
        .call("andWhere", &[&Value::from("o.channel = :channel")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("cart")],
        )?
        .call("setParameter", &[&Value::from("tokenValue"), token_value])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findOneWithCompletedCheckout()`.
fn find_one_with_completed_checkout(this: &Value, args: &[Value]) -> Outcome {
    let token_value = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "andWhere",
            &[&Value::from("o.checkoutState = :checkoutState")],
        )?
        .call("andWhere", &[&Value::from("o.tokenValue = :tokenValue")])?
        .call(
            "setParameter",
            &[&Value::from("checkoutState"), &Value::from("completed")],
        )?
        .call("setParameter", &[&Value::from("tokenValue"), token_value])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `createPaidOrdersInChannelPlacedWithinDateRangeQueryBuilder()`.
fn create_paid_orders_in_channel_placed_within_date_range_query_builder(
    this: &Value,
    args: &[Value],
) -> Outcome {
    let channel = &args[0];
    let start_date = &args[1];
    let end_date = &args[2];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "andWhere",
            &[&Value::from("o.paymentState = :paymentState")],
        )?
        .call("andWhere", &[&Value::from("o.channel = :channel")])?
        .call(
            "andWhere",
            &[&Value::from("o.checkoutCompletedAt >= :startDate")],
        )?
        .call(
            "andWhere",
            &[&Value::from("o.checkoutCompletedAt <= :endDate")],
        )?
        .call(
            "setParameter",
            &[&Value::from("paymentState"), &Value::from("paid")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("setParameter", &[&Value::from("startDate"), start_date])?
        .call("setParameter", &[&Value::from("endDate"), end_date])
}

/// `countNewByChannel()`.
fn count_new_by_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("COUNT(o.id)")])?
        .call("andWhere", &[&Value::from("o.state = :state")])?
        .call("andWhere", &[&Value::from("o.channel = :channel")])?
        .call(
            "setParameter",
            &[&Value::from("state"), &Value::from("new")],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("getQuery", &[])?
        .call("getSingleScalarResult", &[])
}
