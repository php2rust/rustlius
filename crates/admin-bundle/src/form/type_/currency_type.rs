//! `CurrencyType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/CurrencyType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\CurrencyType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Currency\Repository\CurrencyRepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private readonly CurrencyRepositoryInterface $currencyRepository")
        .method(
            "__construct(CurrencyRepositoryInterface $currencyRepository)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .method(
            "private getAvailableCurrencies(): array",
            get_available_currencies,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("currencyRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let mut options = Value::from(php_array!["label" => "sylius.form.currency.code", "choice_loader" => Value::Null, "autocomplete" => true, "placeholder" => "sylius.form.currency.select"]);
let currency = event.call("getData", &[])?;
if currency.is_a(r"Sylius\Component\Currency\Model\CurrencyInterface") && !currency.call("getCode", &[])?.is_null() {
php::assign(&mut options, &[Some("disabled".into())], Value::from(true))?;
php::assign(&mut options, &[Some("choices".into())], Value::from(php_array![php::key(&intl::currency(&[&currency.call("getCode", &[])?])?)? => currency.call("getCode", &[])?]))?;
} else {
php::assign(&mut options, &[Some("choices".into())], php::array_flip(&[&this.call("getAvailableCurrencies", &[])?])?)?;
}
let form = event.call("getForm", &[])?;
form.call("add", &[&Value::from("code"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CurrencyType"), &options])?;
Ok(Value::Null) }) }])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_currency".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CurrencyBundle\Form\Type\CurrencyType".into())
}

/// `getAvailableCurrencies()`.
fn get_available_currencies(this: &Value, _: &[Value]) -> Outcome {
    let mut available_currencies =
        call_static(r"Symfony\Component\Intl\Currencies", "getNames", &[])?;
    let defined_currencies = this.get("currencyRepository")?.call("findAll", &[])?;
    for (_, currency) in defined_currencies.pairs()? {
        php::unset(&mut available_currencies, &currency.call("getCode", &[])?)?;
    }
    Ok(available_currencies)
}
