//! `ProductVariantController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Controller/ProductVariantController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Controller\ProductVariantController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Controller\ResourceController")
        .import(&[
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method(
            "updatePositionsAction(Request $request): Response",
            update_positions_action,
        )
        .register();
}

/// `updatePositionsAction()`.
fn update_positions_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let data = php::json_decode(&[&request.call("getContent", &[])?, &Value::from(true)])?;
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("update")])?;
    let product_variants_to_update = match data.item(&Value::from("productVariants"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    if configuration
        .call("isCsrfProtectionEnabled", &[])?
        .is_truthy()
        && !this
            .call(
                "isCsrfTokenValid",
                &[
                    &Value::from("update-product-variant-position"),
                    &match data.item(&Value::from("_csrf_token"))? {
                        Value::Null => "".into(),
                        value => value,
                    },
                ],
            )?
            .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[&Value::from(403), &Value::from("Invalid csrf token.")],
        )?);
    }
    if php::in_array(&[
        &request.call("getMethod", &[])?,
        &Value::from(php_array!["POST", "PUT", "PATCH"]),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        for (_, product_variant_to_update) in product_variants_to_update.pairs()? {
            if !php::is_numeric(&[&product_variant_to_update.item(&Value::from("position"))?])?
                .is_truthy()
            {
                return Err(php::exception(
                    r"Symfony\Component\HttpKernel\Exception\HttpException",
                    &[
                        &Value::from(406),
                        &php::sprintf(&[
                            &Value::from("The product variant position \"%s\" is invalid."),
                            &product_variant_to_update.item(&Value::from("position"))?,
                        ])?,
                    ],
                )?);
            }
            let product_variant = this.get("repository")?.call(
                "findOneBy",
                &[&Value::from(
                    php_array!["id" => product_variant_to_update.item(&Value::from("id"))?],
                )],
            )?;
            product_variant.call(
                "setPosition",
                &[&php::intval(
                    &product_variant_to_update.item(&Value::from("position"))?,
                )],
            )?;
            this.get("manager")?.call("flush", &[])?;
        }
    }
    construct(r"Symfony\Component\HttpFoundation\JsonResponse", &[])
}
