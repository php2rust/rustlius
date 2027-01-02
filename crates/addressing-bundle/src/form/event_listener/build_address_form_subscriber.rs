//! `BuildAddressFormSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/EventListener/BuildAddressFormSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AddressingBundle\Form\EventListener\BuildAddressFormSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectRepository",
            r"Sylius\Component\Addressing\Model\CountryInterface",
            r"Symfony\Component\Form\FormEvent",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\Form\FormInterface",
        ])
        .property("private ObjectRepository $countryRepository")
        .property("private FormFactoryInterface $formFactory")
        .method(
            "__construct(ObjectRepository $countryRepository, FormFactoryInterface $formFactory)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSetData(FormEvent $event): void", pre_set_data)
        .method("preSubmit(FormEvent $event): void", pre_submit)
        .method(
            "private createProvinceCodeChoiceForm(\
                 CountryInterface $country, ?string $provinceCode = null): FormInterface",
            create_province_code_choice_form,
        )
        .method(
            "private createProvinceNameTextForm(?string $provinceName = null): FormInterface",
            create_province_name_text_form,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("countryRepository", args[0].clone())?;
    this.set("formFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["form.pre_set_data" => "preSetData", "form.pre_submit" => "preSubmit"],
    ))
}

/// `preSetData()`.
fn pre_set_data(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let address = event.call("getData", &[])?;
    if address.is_null() {
        return Ok(Value::Null);
    }
    let country_code = address.call("getCountryCode", &[])?;
    if country_code.is_null() {
        return Ok(Value::Null);
    }
    let country = this.get("countryRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => country_code.clone()])],
    )?;
    if country.is_null() {
        return Ok(Value::Null);
    }
    let form = event.call("getForm", &[])?;
    if country.call("hasProvinces", &[])?.is_truthy() {
        form.call(
            "add",
            &[&this.call(
                "createProvinceCodeChoiceForm",
                &[&country, &address.call("getProvinceCode", &[])?],
            )?],
        )?;
        return Ok(Value::Null);
    }
    form.call(
        "add",
        &[&this.call(
            "createProvinceNameTextForm",
            &[&address.call("getProvinceName", &[])?],
        )?],
    )?;
    Ok(Value::Null)
}

/// `preSubmit()`.
fn pre_submit(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let data = event.call("getData", &[])?;
    if !php::is_array(&[&data])?.is_truthy()
        || !php::array_key_exists(&[&Value::from("countryCode"), &data])?.is_truthy()
    {
        return Ok(Value::Null);
    }
    if same(&Value::from(""), &data.item(&Value::from("countryCode"))?) {
        return Ok(Value::Null);
    }
    let country = this.get("countryRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => data.item(&Value::from("countryCode"))?],
        )],
    )?;
    if country.is_null() {
        return Ok(Value::Null);
    }
    let form = event.call("getForm", &[])?;
    if country.call("hasProvinces", &[])?.is_truthy() {
        form.call(
            "add",
            &[&this.call("createProvinceCodeChoiceForm", &[&country])?],
        )?;
        return Ok(Value::Null);
    }
    form.call("add", &[&this.call("createProvinceNameTextForm", &[])?])?;
    Ok(Value::Null)
}

/// `createProvinceCodeChoiceForm()`.
fn create_province_code_choice_form(this: &Value, args: &[Value]) -> Outcome {
    let country = &args[0];
    let province_code = &args[1];
    this.get("formFactory")?.call("createNamed", &[&Value::from("provinceCode"), &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\ProvinceCodeChoiceType"), province_code, &Value::from(php_array!["country" => country.clone(), "auto_initialize" => false, "label" => "sylius.form.address.province", "placeholder" => "sylius.form.province.select"])])
}

/// `createProvinceNameTextForm()`.
fn create_province_name_text_form(this: &Value, args: &[Value]) -> Outcome {
    let province_name = &args[0];
    this.get("formFactory")?.call("createNamed", &[&Value::from("provinceName"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), province_name, &Value::from(php_array!["required" => false, "auto_initialize" => false, "label" => "sylius.form.address.province"])])
}
