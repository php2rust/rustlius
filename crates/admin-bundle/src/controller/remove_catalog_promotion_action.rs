//! `RemoveCatalogPromotionAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Controller/RemoveCatalogPromotionAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Controller\RemoveCatalogPromotionAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
.import(&[r"Sylius\Bundle\CoreBundle\CatalogPromotion\Processor\CatalogPromotionRemovalProcessorInterface", r"Symfony\Component\HttpFoundation\Request", r"Symfony\Component\HttpFoundation\Response"])
.property("private CatalogPromotionRemovalProcessorInterface $catalogPromotionRemovalProcessor")
.method("__construct(\
                 CatalogPromotionRemovalProcessorInterface $catalogPromotionRemovalProcessor)", constructor)
.method("__invoke(Request $request): Response", invoke)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("catalogPromotionRemovalProcessor", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let catalog_promotion_code = request
        .get("attributes")?
        .call("get", &[&Value::from("code")])?;
    if catalog_promotion_code.is_null() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
            &[&Value::from("The catalog promotion has not been found")],
        )?);
    }
    match php::attempt(|| {
        this.get("catalogPromotionRemovalProcessor")?
            .call("removeCatalogPromotion", &[&catalog_promotion_code])?;
        let session = request.call("getSession", &[])?;
        session.call("getFlashBag", &[])?.call(
            "add",
            &[
                &Value::from("success"),
                &Value::from("sylius.catalog_promotion.remove"),
            ],
        )?;
        construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&request
                .get("headers")?
                .call("get", &[&Value::from("referer")])?],
        )
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Promotion\Exception\CatalogPromotionNotFoundException"],
            ) =>
        {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\NotFoundHttpException",
                &[&Value::from("The catalog promotion has not been found")],
            )?);
        }
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Component\Promotion\Exception\InvalidCatalogPromotionStateException"],
            ) =>
        {
            let exception = php::caught(thrown);
            return Err(php::exception(
                r"Symfony\Component\HttpFoundation\Exception\BadRequestException",
                &[&exception.call("getMessage", &[])?],
            )?);
        }
        Err(thrown) => return Err(thrown),
    }
}
