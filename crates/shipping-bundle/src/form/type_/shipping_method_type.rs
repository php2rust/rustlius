//! `ShippingMethodType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/ShippingMethodType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Form\Registry\FormTypeRegistryInterface",
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
        ])
        .property("private string $shippingMethodTranslationType")
        .property("private ServiceRegistryInterface $calculatorRegistry")
        .property("private FormTypeRegistryInterface $formTypeRegistry")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, string \
                 $shippingMethodTranslationType, ServiceRegistryInterface $calculatorRegistry, \
                 FormTypeRegistryInterface $formTypeRegistry)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private addConfigurationField(FormInterface $form, string $calculatorName): void",
            add_configuration_field,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodTranslationType", args[2].clone())?;
    this.set("calculatorRegistry", args[3].clone())?;
    this.set("formTypeRegistry", args[4].clone())?;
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
    builder.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[])?])?.call("add", &[&Value::from("translations"), &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceTranslationsType"), &Value::from(php_array!["entry_type" => this.get("shippingMethodTranslationType")?, "label" => "sylius.form.shipping_method.translations"])])?.call("add", &[&Value::from("minDeliveryTimeDays"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.shipping_method.min_delivery_time_days", "attr" => Value::from(php_array!["min" => 0, "max" => 1000])])])?.call("add", &[&Value::from("maxDeliveryTimeDays"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.shipping_method.max_delivery_time_days", "attr" => Value::from(php_array!["min" => 0, "max" => 1000])])])?.call("add", &[&Value::from("position"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.shipping_method.position"])])?.call("add", &[&Value::from("category"), &Value::from(r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingCategoryChoiceType"), &Value::from(php_array!["required" => false, "placeholder" => "sylius.ui.no_requirement", "label" => "sylius.form.shipping_method.category"])])?.call("add", &[&Value::from("categoryRequirement"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["choices" => Value::from(php_array!["sylius.form.shipping_method.match_none_category_requirement" => 0, "sylius.form.shipping_method.match_any_category_requirement" => 1, "sylius.form.shipping_method.match_all_category_requirement" => 2]), "multiple" => false, "expanded" => true, "label" => "sylius.form.shipping_method.category_requirement"])])?.call("add", &[&Value::from("calculator"), &Value::from(r"Sylius\Bundle\ShippingBundle\Form\Type\CalculatorChoiceType"), &Value::from(php_array!["label" => "sylius.form.shipping_method.calculator", "placeholder" => "sylius.form.shipping_method.select_calculator"])])?.call("add", &[&Value::from("enabled"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.locale.enabled"])])?.call("add", &[&Value::from("rules"), &Value::from(r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodRuleCollectionType"), &Value::from(php_array!["label" => "sylius.form.shipping_method.rules", "button_add_label" => "sylius.form.shipping_method.add_rule", "required" => false])])?.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let method = event.call("getData", &[])?;
if method.is_null() || method.call("getId", &[])?.is_null() {
return Ok(Value::Null);
}
this.call("addConfigurationField", &[&event.call("getForm", &[])?, &method.call("getCalculator", &[])?])?;
Ok(Value::Null) }) }])?.call("addEventListener", &[&Value::from("form.pre_submit"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let data = event.call("getData", &[])?;
if !data.is_truthy() || !php::array_key_exists(&[&Value::from("calculator"), &data])?.is_truthy() {
return Ok(Value::Null);
}
this.call("addConfigurationField", &[&event.call("getForm", &[])?, &data.item(&Value::from("calculator"))?])?;
Ok(Value::Null) }) }])?;
    let mut prototypes = Value::from(PhpArray::new());
    for (name, calculator) in this.get("calculatorRegistry")?.call("all", &[])?.pairs()? {
        let calculator_type = calculator.call("getType", &[])?;
        if !this
            .get("formTypeRegistry")?
            .call("has", &[&calculator_type, &Value::from("default")])?
            .is_truthy()
        {
            continue;
        }
        let form = builder.call(
            "create",
            &[
                &Value::from("configuration"),
                &this
                    .get("formTypeRegistry")?
                    .call("get", &[&calculator_type, &Value::from("default")])?,
            ],
        )?;
        php::assign(
            &mut prototypes,
            &[Some("calculators".into()), Some(name.clone())],
            form.call("getForm", &[])?,
        )?;
    }
    builder.call("setAttribute", &[&Value::from("prototypes"), &prototypes])?;
    Ok(Value::Null)
}

/// `buildView()`.
fn build_view(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let form = &args[1];
    let options = &args[2];
    view.assign_item(
        "vars",
        &[Some("rules_help".into())],
        match options.item(&Value::from("rules_help"))? {
            Value::Null => "".into(),
            value => value,
        },
    )?;
    view.assign_item(
        "vars",
        &[Some("prototypes".into())],
        Value::from(PhpArray::new()),
    )?;
    for (group, prototypes) in form
        .call("getConfig", &[])?
        .call("getAttribute", &[&Value::from("prototypes")])?
        .pairs()?
    {
        for (type_, prototype) in prototypes.pairs()? {
            view.assign_item(
                "vars",
                &[
                    Some("prototypes".into()),
                    Some(php::concat(&[&group, &Value::from("_"), &type_])?),
                ],
                prototype.call("createView", &[view])?,
            )?;
        }
    }
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipping_method".into())
}

/// `addConfigurationField()`.
fn add_configuration_field(this: &Value, args: &[Value]) -> Outcome {
    let form = &args[0];
    let calculator_name = &args[1];
    if same(calculator_name, &Value::from("")) {
        return Ok(Value::Null);
    }
    let calculator = this
        .get("calculatorRegistry")?
        .call("get", &[calculator_name])?;
    let calculator_type = calculator.call("getType", &[])?;
    if !this
        .get("formTypeRegistry")?
        .call("has", &[&calculator_type, &Value::from("default")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    form.call(
        "add",
        &[
            &Value::from("configuration"),
            &this
                .get("formTypeRegistry")?
                .call("get", &[&calculator_type, &Value::from("default")])?,
        ],
    )?;
    Ok(Value::Null)
}
