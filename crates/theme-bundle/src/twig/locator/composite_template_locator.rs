//! `CompositeTemplateLocator`.
//!
//! Upstream: sylius/theme-bundle/src/Twig/Locator/CompositeTemplateLocator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Twig\Locator\CompositeTemplateLocator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateLocatorInterface"])
        .import(&[r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface"])
        .property("private iterable $themedTemplateLocators")
        .setter(
            "__construct(iterable $themedTemplateLocators)",
            "themedTemplateLocators",
        )
        .method(
            "locate(string $template, ThemeInterface $theme): string",
            locate,
        )
        .method("supports(string $template): bool", supports)
        .register();
}

/// `locate()`.
fn locate(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let theme = &args[1];
    for (_, themed_template_locator) in this.get("themedTemplateLocators")?.pairs()? {
        if !themed_template_locator
            .call("supports", &[template])?
            .is_truthy()
        {
            continue;
        }
        match php::attempt(|| themed_template_locator.call("locate", &[template, theme])) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    Err(php::exception(
        r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException",
        &[template, &Value::from(php_array![theme.clone()])],
    )?)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    for (_, themed_template_locator) in this.get("themedTemplateLocators")?.pairs()? {
        if themed_template_locator
            .call("supports", &[template])?
            .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
