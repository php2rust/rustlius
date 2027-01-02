//! `ChannelFormSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/EventSubscriber/ChannelFormSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\EventSubscriber\ChannelFormSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[r"Symfony\Component\Form\FormEvent"])
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSubmit(FormEvent $event): void", pre_submit)
        .method(
            "private resolveLocales(array $locales, string $defaultLocale): array",
            resolve_locales,
        )
        .method(
            "private resolveCurrencies(array $currencies, string $baseCurrency): array",
            resolve_currencies,
        )
        .register();
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["form.pre_submit" => "preSubmit"]))
}

/// `preSubmit()`.
fn pre_submit(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let mut data = event.call("getData", &[])?;
    if !data.is_truthy()
        || !data.item(&Value::from("defaultLocale"))?.is_truthy()
        || !data.item(&Value::from("baseCurrency"))?.is_truthy()
    {
        return Ok(Value::Null);
    }
    {
        let value = this.call(
            "resolveLocales",
            &[
                &match data.item(&Value::from("locales"))? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
                &data.item(&Value::from("defaultLocale"))?,
            ],
        )?;
        php::assign(&mut data, &[Some("locales".into())], value)?;
    }
    {
        let value = this.call(
            "resolveCurrencies",
            &[
                &match data.item(&Value::from("currencies"))? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
                &data.item(&Value::from("baseCurrency"))?,
            ],
        )?;
        php::assign(&mut data, &[Some("currencies".into())], value)?;
    }
    event.call("setData", &[&data])?;
    Ok(Value::Null)
}

/// `resolveLocales()`.
fn resolve_locales(_: &Value, args: &[Value]) -> Outcome {
    let mut locales = args[0].clone();
    let default_locale = &args[1];
    if !locales.is_truthy() {
        return Ok(Value::from(php_array![default_locale.clone()]));
    }
    if !php::in_array(&[default_locale, &locales])?.is_truthy() {
        php::assign(&mut locales, &[None], default_locale.clone())?;
    }
    Ok(locales)
}

/// `resolveCurrencies()`.
fn resolve_currencies(_: &Value, args: &[Value]) -> Outcome {
    let mut currencies = args[0].clone();
    let base_currency = &args[1];
    if !currencies.is_truthy() {
        return Ok(Value::from(php_array![base_currency.clone()]));
    }
    if !php::in_array(&[base_currency, &currencies])?.is_truthy() {
        php::assign(&mut currencies, &[None], base_currency.clone())?;
    }
    Ok(currencies)
}
