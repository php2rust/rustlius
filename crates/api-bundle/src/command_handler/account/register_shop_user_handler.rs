//! `RegisterShopUserHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/RegisterShopUserHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Account\RegisterShopUserHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\ApiBundle\Command\Account\RegisterShopUser",
            r"Sylius\Bundle\CoreBundle\Resolver\CustomerResolverInterface",
            r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface",
            r"Sylius\Component\Core\Model\ShopUserInterface",
            r"Sylius\Component\User\Security\Generator\GeneratorInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Symfony\Component\Messenger\MessageBusInterface",
        ])
        .property("private FactoryInterface $shopUserFactory")
        .property("private ObjectManager $shopUserManager")
        .property("private CustomerResolverInterface $customerResolver")
        .property("private ChannelRepositoryInterface $channelRepository")
        .property("private GeneratorInterface $tokenGenerator")
        .property("private MessageBusInterface $commandBus")
        .method(
            "__construct(\
                 FactoryInterface $shopUserFactory, ObjectManager $shopUserManager, \
                 CustomerResolverInterface $customerResolver, ChannelRepositoryInterface \
                 $channelRepository, GeneratorInterface $tokenGenerator, MessageBusInterface \
                 $commandBus)",
            constructor,
        )
        .method(
            "__invoke(RegisterShopUser $command): ShopUserInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserFactory", args[0].clone())?;
    this.set("shopUserManager", args[1].clone())?;
    this.set("customerResolver", args[2].clone())?;
    this.set("channelRepository", args[3].clone())?;
    this.set("tokenGenerator", args[4].clone())?;
    this.set("commandBus", args[5].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let user = this.get("shopUserFactory")?.call("createNew", &[])?;
    user.call("setPlainPassword", &[&command.get("password")?])?;
    let customer = this
        .get("customerResolver")?
        .call("resolve", &[&command.get("email")?])?;
    if !customer.call("getUser", &[])?.is_null() {
        return Err(php::exception(
            "DomainException",
            &[&php::sprintf(&[
                &Value::from("User with email \"%s\" is already registered."),
                &command.get("email")?,
            ])?],
        )?);
    }
    customer.call("setFirstName", &[&command.get("firstName")?])?;
    customer.call("setLastName", &[&command.get("lastName")?])?;
    customer.call(
        "setSubscribedToNewsletter",
        &[&command.get("subscribedToNewsletter")?],
    )?;
    customer.call("setUser", &[&user])?;
    let channel = this
        .get("channelRepository")?
        .call("findOneByCode", &[&command.get("channelCode")?])?;
    this.get("shopUserManager")?.call("persist", &[&user])?;
    this.get("commandBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\ApiBundle\Command\Account\SendAccountRegistrationEmail",
                &[
                    &command.get("email")?,
                    &command.get("localeCode")?,
                    &command.get("channelCode")?,
                ],
            )?,
            &Value::from(php_array![construct(
                r"Symfony\Component\Messenger\Stamp\DispatchAfterCurrentBusStamp",
                &[]
            )?]),
        ],
    )?;
    if !channel
        .call("isAccountVerificationRequired", &[])?
        .is_truthy()
    {
        user.call("setEnabled", &[&Value::from(true)])?;
        return Ok(user);
    }
    let token = this.get("tokenGenerator")?.call("generate", &[])?;
    user.call("setEmailVerificationToken", &[&token])?;
    this.get("commandBus")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Bundle\ApiBundle\Command\Account\SendShopUserVerificationEmail",
                &[
                    &command.get("email")?,
                    &command.get("localeCode")?,
                    &command.get("channelCode")?,
                ],
            )?,
            &Value::from(php_array![construct(
                r"Symfony\Component\Messenger\Stamp\DispatchAfterCurrentBusStamp",
                &[]
            )?]),
        ],
    )?;
    Ok(user)
}
