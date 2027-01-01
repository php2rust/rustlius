//! What the exceptions of the libraries extend and implement, recorded from
//! PHP by `oracle/record_exceptions.php`.
//!
//! Upstream: none

use std::collections::HashMap;

/// Tells the classes above each exception.
pub fn declare() {
    let recorded = include_str!("../data/exceptions.json");
    let above: HashMap<String, Vec<String>> = serde_json::from_str(recorded).unwrap_or_default();
    php_class::php::register_exceptions(above);
}

#[cfg(test)]
mod tests {
    use php_class::php::is_thrown;
    use php2rs_compatibility_tools::value::Thrown;

    #[test]
    fn a_workflow_exception_is_caught_by_its_interface() {
        super::declare();
        let class = r"Symfony\Component\Workflow\Exception\NotEnabledTransitionException";
        let interface = r"Symfony\Component\Workflow\Exception\ExceptionInterface";
        assert!(is_thrown(&Thrown::new(class, "", 0), &[interface]));
    }
}
