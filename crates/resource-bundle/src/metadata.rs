//! `Sylius\Resource\Metadata\Metadata`: the name of a resource and its
//! configuration.
//!
//! Upstream: sylius/resource-bundle src/Component/src/Metadata/Metadata.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::exception::{Error, Result};

/// The metadata of one resource.
#[derive(Clone, Debug)]
pub struct Metadata {
    application: String,
    name: String,
    parameters: PhpArray,
}

impl Metadata {
    /// `fromAliasAndConfiguration($alias, $parameters)`.
    pub fn from_alias_and_configuration(alias: &str, parameters: PhpArray) -> Result<Self> {
        let Some((application, name)) = alias.split_once('.') else {
            return Err(Error::invalid_argument(format!(
                "Invalid alias \"{alias}\" supplied, it should conform to the following format \"<applicationName>.<name>\"."
            )));
        };
        Ok(Self {
            application: application.to_owned(),
            name: name.to_owned(),
            parameters,
        })
    }

    /// `getAlias()`.
    pub fn alias(&self) -> String {
        format!("{}.{}", self.application, self.name)
    }

    /// `getApplicationName()`.
    pub fn application(&self) -> &str {
        &self.application
    }

    /// `getName()`.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `getParameters()`.
    pub const fn parameters(&self) -> &PhpArray {
        &self.parameters
    }

    /// `getHumanizedName()`.
    pub fn humanized_name(&self) -> String {
        let mut words = String::new();
        for c in self.name.chars() {
            if c.is_ascii_uppercase() {
                words.push('_');
            }
            words.push(c.to_ascii_lowercase());
        }
        words
            .split(|c: char| c == '_' || c.is_ascii_whitespace())
            .filter(|word| !word.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// `getDriver()`: `None` for `false`.
    pub fn driver(&self) -> Option<String> {
        config::truthy(&self.parameters, "driver")
            .then(|| config::opt_string(&self.parameters, "driver"))
            .flatten()
    }

    /// `getParameter($name)`, `None` when there is none.
    pub fn parameter(&self, name: &str) -> Option<&Value> {
        self.parameters.get(&name.into())
    }

    /// `getClass($name)`, `None` when there is none.
    pub fn class(&self, name: &str) -> Option<String> {
        config::opt_string(&config::array(&self.parameters, "classes"), name)
    }

    /// `getServiceId($serviceName)`.
    pub fn service_id(&self, service: &str) -> String {
        format!("{}.{service}.{}", self.application, self.name)
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;

    #[rstest]
    #[case::one_word("app.book", "book")]
    #[case::two_words("app.book_author", "book author")]
    #[case::camel_case("app.bookAuthor", "book author")]
    fn the_name_is_humanized(#[case] alias: &str, #[case] expected: &str) {
        let metadata = Metadata::from_alias_and_configuration(alias, PhpArray::new()).unwrap();

        assert_eq!(metadata.humanized_name(), expected);
    }
}
