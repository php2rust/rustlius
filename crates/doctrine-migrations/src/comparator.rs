//! Port of `Version/Comparator.php` and `Version/AlphabeticalComparator.php`:
//! the order of the versions.
//!
//! Upstream: doctrine/migrations src/Version/Comparator.php

use std::cmp::Ordering;
use std::fmt;

/// The order in which migrations run.
pub trait Comparator: fmt::Debug + Send + Sync {
    /// Whether the version `a` runs before the version `b`.
    fn compare(&self, a: &str, b: &str) -> Ordering;
}

/// The order of the names.
#[derive(Clone, Copy, Debug)]
pub struct AlphabeticalComparator;

impl Comparator for AlphabeticalComparator {
    fn compare(&self, a: &str, b: &str) -> Ordering {
        a.cmp(b)
    }
}
