//! The plural name of the resource "taxon", which is part of the paths of
//! its pages.
//!
//! Upstream: sylius/core-bundle SyliusCoreBundle.php

use php2rs_doctrine_inflector::rules::{
    Patterns, Ruleset, Substitution, Substitutions, Transformations, Word,
};
use php2rs_doctrine_inflector::{Inflector, InflectorError, InflectorFactory};
use resource_bundle::metadata_object::set_inflector;

/// Gives the metadata of the resources the inflector.
pub fn declare() {
    set_inflector(inflector);
}

fn inflector() -> Result<Inflector, InflectorError> {
    let mut factory = InflectorFactory::create()?;
    let taxon = Substitution::new(Word::new("taxon"), Word::new("taxons"));
    let rules = Ruleset::new(
        Transformations::new([]),
        Patterns::new([])?,
        Substitutions::new([taxon]),
    );
    factory.with_plural_rules(Some(rules), false).build()
}
