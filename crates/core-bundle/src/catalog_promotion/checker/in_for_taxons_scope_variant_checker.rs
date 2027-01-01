//! `InForTaxonsScopeVariantChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/CatalogPromotion/Checker/InForTaxonsScopeVariantChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\InForTaxonsScopeVariantChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\CatalogPromotion\Checker\VariantInScopeCheckerInterface",
        ])
        .import(&[
            r"Sylius\Bundle\TaxonomyBundle\Repository\TaxonTreeRepositoryInterface",
            r"Sylius\Component\Core\Model\ProductVariantInterface",
            r"Sylius\Component\Core\Model\TaxonInterface",
            r"Sylius\Component\Promotion\Model\CatalogPromotionScopeInterface",
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
        ])
        .property("private TaxonRepositoryInterface $taxonRepository")
        .property("private TaxonTreeRepositoryInterface $taxonTreeRepository")
        .method(
            "__construct(\
                 TaxonRepositoryInterface $taxonRepository, TaxonTreeRepositoryInterface \
                 $taxonTreeRepository)",
            constructor,
        )
        .method(
            "inScope(\
                 CatalogPromotionScopeInterface $scope, ProductVariantInterface \
                 $productVariant): bool",
            in_scope,
        )
        .method(
            "private getTaxonChildrenCodes(TaxonInterface $taxon): array",
            get_taxon_children_codes,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("taxonRepository", args[0].clone())?;
    this.set("taxonTreeRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `inScope()`.
fn in_scope(this: &Value, args: &[Value]) -> Outcome {
    let scope = &args[0];
    let product_variant = &args[1];
    let configuration = scope.call("getConfiguration", &[])?;
    assert::key_exists(&[
        &configuration,
        &Value::from("taxons"),
        &Value::from("This rule should have configured taxons"),
    ])?;
    let product = product_variant.call("getProduct", &[])?;
    let mut promotion_taxons = configuration.item(&Value::from("taxons"))?;
    for (_, taxon_code) in scope
        .call("getConfiguration", &[])?
        .item(&Value::from("taxons"))?
        .pairs()?
    {
        let taxon = this.get("taxonRepository")?.call(
            "findOneBy",
            &[&Value::from(php_array!["code" => taxon_code.clone()])],
        )?;
        assert::not_null(&[
            &taxon,
            &php::sprintf(&[
                &Value::from("Taxon with code \"%s\" does not exist"),
                &taxon_code,
            ])?,
        ])?;
        promotion_taxons = php::array_merge(&[
            &promotion_taxons,
            &this.call("getTaxonChildrenCodes", &[&taxon])?,
        ])?;
    }
    product.call("getTaxons", &[])?.call(
        "exists",
        &[&{
            let promotion_taxons = promotion_taxons.clone();
            php::closure(move |args| {
                let taxon = &args[1];
                php::in_array(&[
                    &taxon.call("getCode", &[])?,
                    &promotion_taxons,
                    &Value::from(true),
                ])
            })
        }],
    )
}

/// `getTaxonChildrenCodes()`.
fn get_taxon_children_codes(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    let mut children_codes = Value::from(PhpArray::new());
    for (_, taxon_child) in this
        .get("taxonTreeRepository")?
        .call("children", &[taxon])?
        .pairs()?
    {
        php::assign(
            &mut children_codes,
            &[None],
            taxon_child.call("getCode", &[])?,
        )?;
    }
    Ok(children_codes)
}
