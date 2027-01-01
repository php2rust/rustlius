//! `CategoryRequirementEligibilityChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Shipping/Checker/Eligibility/CategoryRequirementEligibilityChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Component\Shipping\Checker\Eligibility\CategoryRequirementEligibilityChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Component\Shipping\Checker\Eligibility\ShippingMethodEligibilityCheckerInterface"])
.import(&[r"Sylius\Component\Shipping\Model\ShippingMethodInterface", r"Sylius\Component\Shipping\Model\ShippingSubjectInterface"])
.method("isEligible(\
                 ShippingSubjectInterface $shippingSubject, ShippingMethodInterface \
                 $shippingMethod): bool", is_eligible)
.register();
}

/// `isEligible()`.
fn is_eligible(_: &Value, args: &[Value]) -> Outcome {
    let shipping_subject = &args[0];
    let shipping_method = &args[1];
    let mut num_shippables;
    let category = shipping_method.call("getCategory", &[])?;
    if !category.is_truthy() {
        return Ok(Value::from(true));
    }
    num_shippables = Value::from(0);
    let mut num_matches = num_shippables.clone();
    for (_, shippable) in shipping_subject.call("getShippables", &[])?.pairs()? {
        num_shippables = ops::add(&num_shippables, &Value::from(1))?;
        if same(&category, &shippable.call("getShippingCategory", &[])?) {
            num_matches = ops::add(&num_matches, &Value::from(1))?;
        }
    }
    Ok({
        let subject = shipping_method.call("getCategoryRequirement", &[])?;
        if same(&subject, &Value::from(0)) {
            Value::from(same(&Value::from(0), &num_matches))
        } else if same(&subject, &Value::from(1)) {
            Value::from(ops::less(&Value::from(0), &num_matches))
        } else if same(&subject, &Value::from(2)) {
            Value::from(same(&num_shippables, &num_matches))
        } else {
            Value::from(false)
        }
    })
}
