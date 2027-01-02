//! `ChannelPricingType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Product/ChannelPricingType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\Product\ChannelPricingType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private ?RepositoryInterface $channelPricingRepository")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, ?RepositoryInterface \
                 $channelPricingRepository = null)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelPricingRepository", args[2].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[1];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("price"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["label" => "sylius.ui.price", "currency" => options.item(&Value::from("channel"))?.call("getBaseCurrency", &[])?.call("getCode", &[])?])])?.call("add", &[&Value::from("originalPrice"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["label" => "sylius.ui.original_price", "required" => false, "currency" => options.item(&Value::from("channel"))?.call("getBaseCurrency", &[])?.call("getCode", &[])?])])?.call("add", &[&Value::from("minimumPrice"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["label" => "sylius.ui.minimum_price", "required" => false, "currency" => options.item(&Value::from("channel"))?.call("getBaseCurrency", &[])?.call("getCode", &[])?])])?;
    builder.call(
        "addEventListener",
        &[&Value::from("form.submit"), &{
            let this = this.clone();
            let options = options.clone();
            php::closure(move |args| {
                let this = &this;
                let event = &args[0];
                let channel_pricing = event.call("getData", &[])?;
                if !channel_pricing.is_a(&this.get("dataClass")?.text()?)
                    || !channel_pricing.is_a(r"Sylius\Component\Core\Model\ChannelPricingInterface")
                {
                    event.call("setData", &[&Value::Null])?;
                    return Ok(Value::Null);
                }
                if channel_pricing.call("getPrice", &[])?.is_null()
                    && channel_pricing.call("getOriginalPrice", &[])?.is_null()
                {
                    event.call("setData", &[&Value::Null])?;
                    if !channel_pricing.call("getId", &[])?.is_null() {
                        this.get("channelPricingRepository")?
                            .call("remove", &[&channel_pricing])?;
                    }
                    return Ok(Value::Null);
                }
                channel_pricing.call(
                    "setChannelCode",
                    &[&options
                        .item(&Value::from("channel"))?
                        .call("getCode", &[])?],
                )?;
                channel_pricing.call(
                    "setProductVariant",
                    &[&options.item(&Value::from("product_variant"))?],
                )?;
                event.call("setData", &[&channel_pricing])?;
                Ok(Value::Null)
            })
        }],
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "configureOptions",
        &[resolver],
    )?;
    resolver
        .call("setRequired", &[&Value::from("channel")])?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("channel"),
                &Value::from(php_array![r"Sylius\Component\Core\Model\ChannelInterface"]),
            ],
        )?
        .call("setDefined", &[&Value::from("product_variant")])?
        .call(
            "setAllowedTypes",
            &[
                &Value::from("product_variant"),
                &Value::from(php_array![
                    "null",
                    r"Sylius\Component\Core\Model\ProductVariantInterface"
                ]),
            ],
        )?
        .call(
            "setDefaults",
            &[&Value::from(
                php_array!["label" => php::lazy_option(move |args| { let options = &args[0];
                options.item(&Value::from("channel"))?.call("getName", &[])
                 })],
            )],
        )?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_channel_pricing".into())
}
