//! `ChannelBasedThemeContext`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Theme/ChannelBasedThemeContext.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Theme\ChannelBasedThemeContext";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Context\ThemeContextInterface"])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
            r"Sylius\Bundle\ThemeBundle\Repository\ThemeRepositoryInterface",
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
        ])
        .property("private false|ThemeInterface|null $theme = false")
        .property("private ChannelContextInterface $channelContext")
        .property("private ThemeRepositoryInterface $themeRepository")
        .method(
            "__construct(\
                 ChannelContextInterface $channelContext, ThemeRepositoryInterface \
                 $themeRepository)",
            constructor,
        )
        .method("getTheme(): ?ThemeInterface", get_theme)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelContext", args[0].clone())?;
    this.set("themeRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `getTheme()`.
fn get_theme(this: &Value, _: &[Value]) -> Outcome {
    if same(&Value::from(false), &this.get("theme")?) {
        match php::attempt(|| {
            let channel = this.get("channelContext")?.call("getChannel", &[])?;
            let theme_name = channel.call("getThemeName", &[])?;
            this.set(
                "theme",
                if theme_name.is_null() {
                    Value::Null
                } else {
                    this.get("themeRepository")?
                        .call("findOneByName", &[&theme_name])?
                },
            )?;
            Ok(())
        }) {
            Ok(()) => {}
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[
                        r"Sylius\Component\Channel\Context\ChannelNotFoundException",
                        "Exception",
                    ],
                ) =>
            {
                return Ok(Value::Null);
            }
            Err(thrown) => return Err(thrown),
        }
    }
    this.get("theme")
}
