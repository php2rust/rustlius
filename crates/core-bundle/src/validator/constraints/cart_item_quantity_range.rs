//! `CartItemQuantityRange`: a `Range` whose maximum is the limit of the shop.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/CartItemQuantityRange.php

use std::sync::Arc;

use php_class::Class;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_validator::constraint;
use symfony_validator::constraint::ConstraintBase;
use symfony_validator::constraints::arguments::{Signature, factory, register};
use symfony_validator::constraints::range::Range;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Validator\Constraints\CartItemQuantityRange";

/// The constraint.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct CartItemQuantityRange {
    base: ConstraintBase,
    pub(super) range: Range,
}

impl CartItemQuantityRange {
    const CLASS: &'static str = CLASS;

    fn php_properties(&self) -> PhpArray {
        let mut properties = self.range.php_properties();
        self.base.properties(&mut properties);
        properties
    }
}

constraint!(CartItemQuantityRange, extends [Range::CLASS] {
    fn validated_by(&self) -> String {
        "sylius_cart_item_quantity_range".to_owned()
    }
});

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(Range::CLASS).register();
    let Some(range) = factory(Range::CLASS) else {
        return;
    };
    let signature = Signature {
        class: CLASS,
        ..range.signature
    };
    register(signature, move |arguments| {
        let made = (range.build)(arguments)?;
        let range = made.downcast_ref::<Range>().cloned();
        Ok(match range {
            Some(range) => Arc::new(CartItemQuantityRange {
                base: range.base.clone(),
                range,
            }),
            None => made,
        })
    });
}
