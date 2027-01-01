//! `ProductTranslationExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig/ProductTranslationExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Twig\ProductTranslationExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Twig\Extension\AbstractExtension")
.import(&[r"Sylius\Bundle\CoreBundle\Provider\ChannelBasedProductTranslationProviderInterface"])
.property("private ChannelBasedProductTranslationProviderInterface $channelBasedProductTranslationProvider")
.method("__construct(\
                 ChannelBasedProductTranslationProviderInterface \
                 $channelBasedProductTranslationProvider)", constructor)
.method("getFunctions(): array", get_functions)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelBasedProductTranslationProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_product_translation"),
            &Value::from(php_array![
                this.get("channelBasedProductTranslationProvider")?,
                "provide"
            ])
        ]
    )?]))
}
