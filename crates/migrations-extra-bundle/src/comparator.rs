//! The order of the migrations of several packages.
//!
//! The library marcj/topsort, which sorts the packages in PHP, is not
//! ported: [`sort`] gives the order of its class `ArraySort`.
//!
//! Upstream: sylius-labs/doctrine-migrations-extra-bundle
//! src/Comparator/TopologicalVersionComparator.php

use std::cmp::Ordering;
use std::sync::Arc;

use doctrine_migrations::comparator::Comparator;
use migrations_bundle::services::ComparatorObject;
use package_bundle::service::{add_class, argument, text};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::{Error, Result};

const CLASS: &str =
    "SyliusLabs\\DoctrineMigrationsExtraBundle\\Comparator\\TopologicalVersionComparator";

/// `TopologicalVersionComparator`: a package runs after those that it needs,
/// and the versions of one package run in the order of their names.
#[derive(Debug)]
struct TopologicalVersionComparator {
    /// The namespaces of the packages in their order.
    namespaces: Vec<String>,
}

impl TopologicalVersionComparator {
    /// The position of the package of a version. A package without a
    /// configuration comes after the others.
    fn priority<'a>(&self, version: &'a str) -> (usize, &'a str) {
        let namespace = version.rsplit_once('\\').map_or("", |(first, _)| first);
        let mut known = self.namespaces.iter();
        match known.position(|known| known == namespace) {
            Some(position) => (position, ""),
            None => (self.namespaces.len(), namespace),
        }
    }
}

impl Comparator for TopologicalVersionComparator {
    fn compare(&self, a: &str, b: &str) -> Ordering {
        let priorities = self.priority(a).cmp(&self.priority(b));
        priorities.then_with(|| a.cmp(b))
    }
}

/// A package, and those that it needs.
type Package = (String, Vec<String>);

/// `ArraySort::sort()`.
fn sort(packages: &[Package]) -> Result<Vec<String>> {
    let mut sorted = Vec::new();
    for (name, _) in packages {
        visit(packages, name, &mut Vec::new(), &mut sorted)?;
    }
    Ok(sorted)
}

/// Adds a package after those that it needs. `parents` are the packages that
/// led to this one.
fn visit(
    packages: &[Package],
    name: &str,
    parents: &mut Vec<String>,
    sorted: &mut Vec<String>,
) -> Result<()> {
    if parents.iter().any(|parent| parent == name) {
        parents.push(name.to_owned());
        return Err(Error::runtime(format!(
            "Circular dependency found: {}",
            parents.join("->")
        )));
    }
    if sorted.iter().any(|known| known == name) {
        return Ok(());
    }
    let (_, needs) = packages
        .iter()
        .find(|(known, _)| known == name)
        .ok_or_else(|| {
            let parent = parents.last().map_or("", String::as_str);
            Error::runtime(format!(
                "Dependency `{name}` not found, required by `{parent}`"
            ))
        })?;
    parents.push(name.to_owned());
    for need in needs {
        visit(packages, need, parents, sorted)?;
    }
    parents.pop();
    sorted.push(name.to_owned());
    Ok(())
}

/// Gives the class of the comparator its constructor.
pub(crate) fn register_class(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[], |arguments| {
        let packages = argument(arguments, 0, "packages");
        let packages: Vec<Package> = packages
            .as_array()
            .into_iter()
            .flat_map(PhpArray::iter)
            .map(|(name, needs)| {
                let needs = needs.as_array().into_iter().flat_map(PhpArray::values);
                (
                    config::string(&config::key(name).into()),
                    needs.map(text).collect(),
                )
            })
            .collect();
        let comparator = TopologicalVersionComparator {
            namespaces: sort(&packages)?,
        };
        Ok::<Value, _>(ComparatorObject::value(CLASS, Arc::new(comparator)))
    });
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::{Comparator as _, TopologicalVersionComparator, sort};

    fn packages(text: &str) -> Vec<super::Package> {
        text.split(' ')
            .map(|package| {
                let (name, needs) = package.split_once(':').unwrap_or((package, ""));
                let needs = needs.split_terminator(',').map(ToOwned::to_owned);
                (name.to_owned(), needs.collect())
            })
            .collect()
    }

    #[rstest]
    #[case::given("a b c", "a b c")]
    #[case::later("a:c b c", "c a b")]
    #[case::deep("a:b b:c c", "c b a")]
    fn sorts_packages(#[case] text: &str, #[case] expected: &str) {
        let names = sort(&packages(text)).expect("an order");
        assert_eq!(names.join(" "), expected);
    }

    #[rstest]
    #[case::missing("a:x", "Dependency `x` not found, required by `a`")]
    #[case::circle("a:b b:a", "Circular dependency found: a->b->a")]
    fn refuses_packages(#[case] text: &str, #[case] expected: &str) {
        let error = sort(&packages(text)).expect_err("no order");
        assert_eq!(error.message(), expected);
    }

    #[rstest]
    #[case::package_first("B\\V1", "A\\V2", "B\\V1 A\\V2")]
    #[case::name("A\\V2", "A\\V1", "A\\V1 A\\V2")]
    #[case::unknown_last("X\\V1", "A\\V9", "A\\V9 X\\V1")]
    fn sorts_versions(#[case] a: &str, #[case] b: &str, #[case] expected: &str) {
        let comparator = TopologicalVersionComparator {
            namespaces: sort(&packages("A:B B")).expect("an order"),
        };
        let mut versions = [a, b];
        versions.sort_by(|a, b| comparator.compare(a, b));
        assert_eq!(versions.join(" "), expected);
    }
}
