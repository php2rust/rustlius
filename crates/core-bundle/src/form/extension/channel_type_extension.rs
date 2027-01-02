//! `ChannelTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/ChannelTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Extension\ChannelTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Symfony\Component\Form\AbstractTypeExtension",
        "buildForm",
        &[builder, options],
    )?;
    builder.call("add", &[&Value::from("locales"), &Value::from(r"Sylius\Bundle\LocaleBundle\Form\Type\LocaleChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.locales", "required" => false, "multiple" => true])])?.call("add", &[&Value::from("defaultLocale"), &Value::from(r"Sylius\Bundle\LocaleBundle\Form\Type\LocaleChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.locale_default", "required" => true, "placeholder" => Value::Null])])?.call("add", &[&Value::from("currencies"), &Value::from(r"Sylius\Bundle\CurrencyBundle\Form\Type\CurrencyChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.currencies", "required" => false, "multiple" => true])])?.call("add", &[&Value::from("countries"), &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\CountryChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.countries", "required" => false, "multiple" => true, "expanded" => false])])?.call("add", &[&Value::from("defaultTaxZone"), &Value::from(r"Sylius\Bundle\AddressingBundle\Form\Type\ZoneChoiceType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.channel.tax_zone_default", "zone_scope" => "tax"])])?.call("add", &[&Value::from("taxCalculationStrategy"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\TaxCalculationStrategyChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.tax_calculation_strategy"])])?.call("add", &[&Value::from("contactEmail"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\EmailType"), &Value::from(php_array!["label" => "sylius.form.channel.contact_email", "required" => false])])?.call("add", &[&Value::from("contactPhoneNumber"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.channel.contact_phone_number"])])?.call("add", &[&Value::from("skippingShippingStepAllowed"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.channel.skipping_shipping_step_allowed", "required" => false])])?.call("add", &[&Value::from("skippingPaymentStepAllowed"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.channel.skipping_payment_step_allowed", "required" => false])])?.call("add", &[&Value::from("accountVerificationRequired"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.channel.account_verification_required", "required" => false])])?.call("add", &[&Value::from("shippingAddressInCheckoutRequired"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.shipping_address_in_checkout_required", "choices" => Value::from(php_array!["sylius.ui.billing_address" => false, "sylius.ui.shipping_address" => true]), "placeholder" => false, "multiple" => false, "expanded" => true, "required" => false])])?.call("add", &[&Value::from("shopBillingData"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\ShopBillingDataType"), &Value::from(php_array!["label" => "sylius.form.channel.shop_billing_data"])])?.call("add", &[&Value::from("menuTaxon"), &Value::from(r"Sylius\Bundle\TaxonomyBundle\Form\Type\TaxonAutocompleteChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.menu_taxon"])])?.call("add", &[&Value::from("channelPriceHistoryConfig"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\ChannelPriceHistoryConfigType"), &Value::from(php_array!["label" => false, "required" => false])])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\CoreBundle\Form\EventSubscriber\AddBaseCurrencySubscriber", &[])?])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\CoreBundle\Form\EventSubscriber\ChannelFormSubscriber", &[])?])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\ChannelBundle\Form\Type\ChannelType"
    ]))
}
