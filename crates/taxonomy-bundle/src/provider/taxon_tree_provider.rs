//! `TaxonTreeProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Provider/TaxonTreeProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\TaxonomyBundle\Provider\TaxonTreeProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Taxonomy\Provider\TaxonTreeProviderInterface"])
        .import(&[
            r"Gedmo\Tree\Entity\Repository\NestedTreeRepository",
            r"Sylius\Component\Taxonomy\Model\TaxonInterface",
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
        ])
        .property("private TaxonRepositoryInterface $taxonRepository")
        .property("private NestedTreeRepository $taxonTreeRepository")
        .method(
            "__construct(\
                 TaxonRepositoryInterface $taxonRepository, NestedTreeRepository \
                 $taxonTreeRepository)",
            constructor,
        )
        .method(
            "getBranchWith(string $taxonCode, bool $includeRoot = false): array",
            get_branch_with,
        )
        .method(
            "getPathTo(string $taxonCode, bool $includeRoot = false): array",
            get_path_to,
        )
        .method("private getTaxon(string $code): TaxonInterface", get_taxon)
        .method(
            "private static filterRootTaxon(array $taxons, bool $includeRoot): array",
            filter_root_taxon,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("taxonRepository", args[0].clone())?;
    this.set("taxonTreeRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `getBranchWith()`.
fn get_branch_with(this: &Value, args: &[Value]) -> Outcome {
    let taxon_code = &args[0];
    let include_root = &args[1];
    let taxon = this.call("getTaxon", &[taxon_code])?;
    this.call(
        "filterRootTaxon",
        &[
            &php::array_merge(&[
                &this
                    .get("taxonTreeRepository")?
                    .call("getPath", &[&taxon])?,
                &this
                    .get("taxonTreeRepository")?
                    .call("getChildren", &[&taxon])?,
            ])?,
            include_root,
        ],
    )
}

/// `getPathTo()`.
fn get_path_to(this: &Value, args: &[Value]) -> Outcome {
    let taxon_code = &args[0];
    let include_root = &args[1];
    this.call(
        "filterRootTaxon",
        &[
            &this
                .get("taxonTreeRepository")?
                .call("getPath", &[&this.call("getTaxon", &[taxon_code])?])?,
            include_root,
        ],
    )
}

/// `getTaxon()`.
fn get_taxon(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let taxon = this.get("taxonRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => code.clone()])],
    )?;
    if taxon.is_null() {
        return Err(php::to_thrown(&call_static(
            r"Sylius\Component\Taxonomy\Exception\TaxonNotFoundException",
            "withCode",
            &[code],
        )?));
    }
    Ok(taxon)
}

/// `filterRootTaxon()`.
fn filter_root_taxon(_: &Value, args: &[Value]) -> Outcome {
    let taxons = &args[0];
    let include_root = &args[1];
    if include_root.is_truthy() {
        return Ok(taxons.clone());
    }
    php::array_values(&[&php::array_filter(&[
        taxons,
        &php::closure(move |args| {
            let taxon = &args[0];
            Ok(Value::from(!taxon.call("isRoot", &[])?.is_truthy()))
        }),
    ])?])
}
