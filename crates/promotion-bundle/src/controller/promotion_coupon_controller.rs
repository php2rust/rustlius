//! `PromotionCouponController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PromotionBundle/Controller/PromotionCouponController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PromotionBundle\Controller\PromotionCouponController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Controller\ResourceController")
        .import(&[
            r"Sylius\Component\Promotion\Generator\PromotionCouponGeneratorInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method(
            "generateAction(Request $request): Response",
            generate_action,
        )
        .method(
            "protected getGenerator(): PromotionCouponGeneratorInterface",
            get_generator,
        )
        .register();
}

/// `generateAction()`.
fn generate_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    let promotion_id = request
        .get("attributes")?
        .call("get", &[&Value::from("promotionId")])?;
    if promotion_id.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&Value::from("No promotion id given.")],
        )?);
    }
    let promotion = this
        .get("container")?
        .call("get", &[&Value::from("sylius.repository.promotion")])?
        .call("find", &[&promotion_id])?;
    if promotion.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&Value::from("Promotion not found.")],
        )?);
    }
    let form = this
        .get("container")?
        .call("get", &[&Value::from("form.factory")])?
        .call(
            "create",
            &[&php::strval(&configuration.call("getFormType", &[])?)?],
        )?;
    form.call("handleRequest", &[request])?;
    if form.call("isSubmitted", &[])?.is_truthy() && form.call("isValid", &[])?.is_truthy() {
        this.call("getGenerator", &[])?
            .call("generate", &[&promotion, &form.call("getData", &[])?])?;
        this.get("flashHelper")?.call(
            "addSuccessFlash",
            &[&configuration, &Value::from("generate")],
        )?;
        return this
            .get("redirectHandler")?
            .call("redirectToResource", &[&configuration, &promotion]);
    }
    if !configuration.call("isHtmlRequest", &[])?.is_truthy() {
        return this.call("createRestView", &[&configuration, &form]);
    }
    this.call("render", &[&configuration.call("getTemplate", &[&Value::from("generate.html")])?, &Value::from(php_array!["configuration" => configuration.clone(), "metadata" => this.get("metadata")?, "promotion" => promotion.clone(), "form" => form.call("createView", &[])?])])
}

/// `getGenerator()`.
fn get_generator(this: &Value, _: &[Value]) -> Outcome {
    this.get("container")?
        .call("get", &[&Value::from("sylius.generator.promotion_coupon")])
}
