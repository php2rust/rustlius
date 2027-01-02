//! `ProductTaxonController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Controller/ProductTaxonController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Controller\ProductTaxonController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Controller\ResourceController")
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration",
            r"Sylius\Component\Core\Positioner\PositionerInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
        ])
        .method(
            "updateProductTaxonsPositionsAction(Request $request): Response",
            update_product_taxons_positions_action,
        )
        .method(
            "private updatePositions(array $productTaxonPositions, int $maxPosition): void",
            update_positions,
        )
        .method(
            "private getMaxPosition(mixed $productTaxonId): int",
            get_max_position,
        )
        .method(
            "private validateCsrfProtection(\
                 string $csrfToken, RequestConfiguration $configuration): void",
            validate_csrf_protection,
        )
        .method(
            "private shouldProductsPositionsBeUpdated(\
                 Request $request, ?array $productTaxons): bool",
            should_products_positions_be_updated,
        )
        .method(
            "private getPositioner(): PositionerInterface",
            get_positioner,
        )
        .method("private getMainRequest(): Request", get_main_request)
        .register();
}

/// `updateProductTaxonsPositionsAction()`.
fn update_product_taxons_positions_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let data = php::json_decode(&[&request.call("getContent", &[])?, &Value::from(true)])?;
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&this.get("metadata")?, request])?;
    this.call(
        "validateCsrfProtection",
        &[
            &match data.item(&Value::from("_csrf_token"))? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
            &configuration,
        ],
    )?;
    this.call("isGrantedOr403", &[&configuration, &Value::from("update")])?;
    let mut product_taxons_positions = match data.item(&Value::from("productTaxons"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    product_taxons_positions = php::array_combine(&[
        &php::array_column(&[&product_taxons_positions, &Value::from("id")])?,
        &php::array_column(&[&product_taxons_positions, &Value::from("position")])?,
    ])?;
    if !this
        .call(
            "shouldProductsPositionsBeUpdated",
            &[request, &product_taxons_positions],
        )?
        .is_truthy()
    {
        return construct(r"Symfony\Component\HttpFoundation\JsonResponse", &[]);
    }
    let max_position = this.call(
        "getMaxPosition",
        &[&php::array_keys(&[&product_taxons_positions])?.item(&Value::from(0))?],
    )?;
    match php::attempt(|| {
        this.call(
            "updatePositions",
            &[&product_taxons_positions, &max_position],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["InvalidArgumentException"]) => {
            let exception = php::caught(thrown);
            let session = this.call("getMainRequest", &[])?.call("getSession", &[])?;
            session.call("getFlashBag", &[])?.call(
                "add",
                &[&Value::from("error"), &exception.call("getMessage", &[])?],
            )?;
        }
        Err(thrown) => return Err(thrown),
    }
    construct(r"Symfony\Component\HttpFoundation\JsonResponse", &[])
}

/// `updatePositions()`.
fn update_positions(this: &Value, args: &[Value]) -> Outcome {
    let product_taxon_positions = &args[0];
    let max_position = &args[1];
    let positioner = this.call("getPositioner", &[])?;
    let mut modified_product_taxons = Value::from(PhpArray::new());
    let product_taxons = this.get("repository")?.call(
        "findBy",
        &[&Value::from(
            php_array!["id" => php::array_keys(&[product_taxon_positions])?],
        )],
    )?;
    for (_, product_taxon) in product_taxons.pairs()? {
        let mut new_product_taxon_position =
            product_taxon_positions.item(&product_taxon.call("getId", &[])?)?;
        if !php::is_numeric(&[&new_product_taxon_position])?.is_truthy() {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("The position \"%s\" is invalid."),
                    &new_product_taxon_position,
                ])?],
            )?);
        }
        new_product_taxon_position = php::intval(&new_product_taxon_position);
        if !positioner
            .call(
                "hasPositionChanged",
                &[&product_taxon, &new_product_taxon_position],
            )?
            .is_truthy()
        {
            continue;
        }
        php::assign(
            &mut modified_product_taxons,
            &[None],
            Value::from(
                php_array!["productTaxon" => product_taxon.clone(), "newPosition" => new_product_taxon_position.clone()],
            ),
        )?;
    }
    for (_, modified_product_taxon) in modified_product_taxons.pairs()? {
        positioner.call(
            "updatePosition",
            &[
                &modified_product_taxon.item(&Value::from("productTaxon"))?,
                &modified_product_taxon.item(&Value::from("newPosition"))?,
                max_position,
            ],
        )?;
        this.get("manager")?.call("flush", &[])?;
    }
    Ok(Value::Null)
}

/// `getMaxPosition()`.
fn get_max_position(this: &Value, args: &[Value]) -> Outcome {
    let product_taxon_id = &args[0];
    let product_taxon = this.get("repository")?.call("find", &[product_taxon_id])?;
    ops::sub(
        &this.get("repository")?.call(
            "count",
            &[&Value::from(
                php_array!["taxon" => product_taxon.call("getTaxon", &[])?],
            )],
        )?,
        &Value::from(1),
    )
}

/// `validateCsrfProtection()`.
fn validate_csrf_protection(this: &Value, args: &[Value]) -> Outcome {
    let csrf_token = &args[0];
    let configuration = &args[1];
    if configuration
        .call("isCsrfProtectionEnabled", &[])?
        .is_truthy()
        && !this
            .call(
                "isCsrfTokenValid",
                &[&Value::from("update-product-taxon-position"), csrf_token],
            )?
            .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[&Value::from(403), &Value::from("Invalid csrf token.")],
        )?);
    }
    Ok(Value::Null)
}

/// `shouldProductsPositionsBeUpdated()`.
fn should_products_positions_be_updated(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let product_taxons = &args[1];
    Ok(Value::from(
        php::in_array(&[
            &request.call("getMethod", &[])?,
            &Value::from(php_array!["POST", "PUT", "PATCH"]),
            &Value::from(true),
        ])?
        .is_truthy()
            && !product_taxons.is_null()
            && !same(&Value::from(PhpArray::new()), product_taxons),
    ))
}

/// `getPositioner()`.
fn get_positioner(this: &Value, _: &[Value]) -> Outcome {
    let positioner = this.call(
        "get",
        &[&Value::from(
            r"Sylius\Component\Core\Positioner\PositionerInterface",
        )],
    )?;
    Ok(positioner)
}

/// `getMainRequest()`.
fn get_main_request(this: &Value, _: &[Value]) -> Outcome {
    let request_stack = this.call("get", &[&Value::from("request_stack")])?;
    request_stack.call("getMainRequest", &[])
}
