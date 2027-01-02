//! `PromotionCouponGeneratorInstructionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Form/Type/PromotionCouponGeneratorInstructionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\PromotionBundle\Form\Type\PromotionCouponGeneratorInstructionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Form\AbstractType").implements(&[r"Symfony\Component\Form\DataMapperInterface"])
.import(&[r"Sylius\Component\Promotion\Factory\PromotionCouponGeneratorInstructionFactoryInterface", r"Symfony\Component\Form\DataMapperInterface", r"Symfony\Component\Form\FormBuilderInterface", r"Symfony\Component\OptionsResolver\OptionsResolver", "Traversable"])
.property("private DataMapperInterface $propertyPathDataMapper")
.property("private PromotionCouponGeneratorInstructionFactoryInterface $promotionCouponGeneratorInstructionFactory")
.property("private string $dataClass")
.property("private array $validationGroups")
.method("__construct(\
                 DataMapperInterface $propertyPathDataMapper, \
                 PromotionCouponGeneratorInstructionFactoryInterface \
                 $promotionCouponGeneratorInstructionFactory, string $dataClass, array \
                 $validationGroups = [])", constructor)
.method("buildForm(FormBuilderInterface $builder, array $options): void", build_form)
.method("configureOptions(OptionsResolver $resolver): void", configure_options)
.method("mapDataToForms($viewData, Traversable $forms): void", map_data_to_forms)
.method("mapFormsToData(Traversable $forms, $viewData)", map_forms_to_data)
.method("getBlockPrefix(): string", get_block_prefix)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("propertyPathDataMapper", args[0].clone())?;
    this.set(
        "promotionCouponGeneratorInstructionFactory",
        args[1].clone(),
    )?;
    this.set("dataClass", args[2].clone())?;
    this.set("validationGroups", args[3].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("amount"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.promotion_coupon_generator_instruction.amount"])])?.call("add", &[&Value::from("prefix"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.promotion_coupon_generator_instruction.prefix", "required" => false])])?.call("add", &[&Value::from("codeLength"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.promotion_coupon_generator_instruction.code_length"])])?.call("add", &[&Value::from("suffix"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.promotion_coupon_generator_instruction.suffix", "required" => false])])?.call("add", &[&Value::from("usageLimit"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.promotion_coupon_generator_instruction.usage_limit"])])?.call("add", &[&Value::from("expiresAt"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\DateType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.promotion_coupon_generator_instruction.expires_at", "widget" => "single_text"])])?.call("add", &[&Value::from("trackUsage"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.promotion_coupon.track_usage", "help" => "sylius.form.promotion_coupon.track_usage_details", "required" => false])])?.call("setDataMapper", &[this])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["data_class" => this.get("dataClass")?, "validation_groups" => this.get("validationGroups")?])])?;
    Ok(Value::Null)
}

/// `mapDataToForms()`.
fn map_data_to_forms(this: &Value, args: &[Value]) -> Outcome {
    let view_data = &args[0];
    let forms = &args[1];
    if view_data.is_null() {
        let forms_array = php::iterator_to_array(&[forms])?;
        if forms_array.has_item(&Value::from("trackUsage"))? {
            forms_array
                .item(&Value::from("trackUsage"))?
                .call("setData", &[&Value::from(true)])?;
        }
        return Ok(Value::Null);
    }
    this.get("propertyPathDataMapper")?
        .call("mapDataToForms", &[view_data, forms])?;
    Ok(Value::Null)
}

/// `mapFormsToData()`, which gives the changed `$viewData` back.
fn map_forms_to_data(this: &Value, args: &[Value]) -> Outcome {
    let mut data = PhpArray::new();
    for (_, form) in args[0].pairs()? {
        let name = form.call("getName", &[])?.text()?;
        data.insert(name.as_str(), form.call("getData", &[])?);
    }
    this.get("promotionCouponGeneratorInstructionFactory")?
        .call("createFromArray", &[&data.into()])
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_promotion_coupon_generator_instruction".into())
}
