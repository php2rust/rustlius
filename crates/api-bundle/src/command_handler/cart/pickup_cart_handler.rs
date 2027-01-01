//! `PickupCartHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Cart/PickupCartHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Cart\PickupCartHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\ApiBundle\Command\Cart\PickupCart",
            r"Sylius\Bundle\CoreBundle\Factory\OrderFactoryInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Model\OrderInterface",
            r"Sylius\Component\Core\Repository\CustomerRepositoryInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Resource\Generator\RandomnessGeneratorInterface",
        ])
        .property("private OrderFactoryInterface $cartFactory")
        .property("private OrderRepositoryInterface $cartRepository")
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private ObjectManager $orderManager")
        .property("private RandomnessGeneratorInterface $generator")
        .property("private CustomerRepositoryInterface $customerRepository")
        .property("private int $tokenLength")
        .method(
            "__construct(\
                 OrderFactoryInterface $cartFactory, OrderRepositoryInterface $cartRepository, \
                 ChannelRepositoryInterface $channelRepository, ObjectManager $orderManager, \
                 RandomnessGeneratorInterface $generator, CustomerRepositoryInterface \
                 $customerRepository, int $tokenLength = 64)",
            constructor,
        )
        .method("__invoke(PickupCart $pickupCart): OrderInterface", invoke)
        .method(
            "private createCart(\
                 ChannelInterface $channel, ?CustomerInterface $customer, PickupCart \
                 $pickupCart): OrderInterface",
            create_cart,
        )
        .method(
            "private hasLocaleWithLocaleCode(\
                 ChannelInterface $channel, ?string $localeCode): bool",
            has_locale_with_locale_code,
        )
        .method(
            "private getLocaleCode(?string $localeCode, ChannelInterface $channel): string",
            get_locale_code,
        )
        .method("private generateTokenValue(): string", generate_token_value)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("cartFactory", args[0].clone())?;
    this.set("cartRepository", args[1].clone())?;
    this.set("channelRepository", args[2].clone())?;
    this.set("orderManager", args[3].clone())?;
    this.set("generator", args[4].clone())?;
    this.set("customerRepository", args[5].clone())?;
    this.set("tokenLength", args[6].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let pickup_cart = &args[0];
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&pickup_cart.get("channelCode")?])?;
    assert::is_instance_of(&[
        &channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    let mut customer = Value::Null;
    if !pickup_cart.get("email")?.is_null() {
        customer = this.get("customerRepository")?.call(
            "findOneBy",
            &[&Value::from(
                php_array!["email" => pickup_cart.get("email")?],
            )],
        )?;
    }
    if customer.is_null() {
        return this.call("createCart", &[&channel, &Value::Null, pickup_cart]);
    }
    let active_cart = this.get("cartRepository")?.call(
        "findLatestNotEmptyCartByChannelAndCustomer",
        &[&channel, &customer],
    )?;
    if active_cart.is_null() {
        return this.call("createCart", &[&channel, &customer, pickup_cart]);
    }
    if active_cart.call("getTokenValue", &[])?.is_null() {
        active_cart.call(
            "setTokenValue",
            &[&match pickup_cart.get("tokenValue")? {
                Value::Null => this.call("generateTokenValue", &[])?,
                value => value,
            }],
        )?;
        this.get("orderManager")?.call("persist", &[&active_cart])?;
    }
    Ok(active_cart)
}

/// `createCart()`.
fn create_cart(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let customer = &args[1];
    let pickup_cart = &args[2];
    let cart = this.get("cartFactory")?.call(
        "createNewCart",
        &[
            channel,
            customer,
            &this.call("getLocaleCode", &[&pickup_cart.get("localeCode")?, channel])?,
            &match pickup_cart.get("tokenValue")? {
                Value::Null => this.call("generateTokenValue", &[])?,
                value => value,
            },
        ],
    )?;
    this.get("orderManager")?.call("persist", &[&cart])?;
    Ok(cart)
}

/// `hasLocaleWithLocaleCode()`.
fn has_locale_with_locale_code(_: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let locale_code = &args[1];
    let locales = channel.call("getLocales", &[])?;
    let locale_with_expected_code = locales.call(
        "filter",
        &[&{
            let locale_code = locale_code.clone();
            php::closure(move |args| {
                let locale = &args[0];
                Ok(Value::from(same(
                    &locale.call("getCode", &[])?,
                    &locale_code,
                )))
            })
        }],
    )?;
    Ok(Value::from(
        !locale_with_expected_code.call("isEmpty", &[])?.is_truthy(),
    ))
}

/// `getLocaleCode()`.
fn get_locale_code(this: &Value, args: &[Value]) -> Outcome {
    let mut locale_code = args[0].clone();
    let channel = &args[1];
    if locale_code.is_null() {
        let locale = channel.call("getDefaultLocale", &[])?;
        locale_code = locale.call("getCode", &[])?;
    }
    if !this
        .call("hasLocaleWithLocaleCode", &[channel, &locale_code])?
        .is_truthy()
    {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Cannot pick up cart, locale code \"%s\" does not exist."),
                &locale_code,
            ])?],
        )?);
    }
    Ok(locale_code)
}

/// `generateTokenValue()`.
fn generate_token_value(this: &Value, _: &[Value]) -> Outcome {
    this.get("generator")?
        .call("generateUriSafeString", &[&this.get("tokenLength")?])
}
