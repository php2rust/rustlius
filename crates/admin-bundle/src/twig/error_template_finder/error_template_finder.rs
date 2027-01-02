//! `ErrorTemplateFinder`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/ErrorTemplateFinder/ErrorTemplateFinder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\ErrorTemplateFinder\ErrorTemplateFinder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\UiBundle\Twig\ErrorTemplateFinder\ErrorTemplateFinderInterface",
        ])
        .import(&[
            r"Sylius\Bundle\AdminBundle\Provider\LoggedInAdminUserProviderInterface",
            r"Sylius\Bundle\CoreBundle\SectionResolver\SectionProviderInterface",
            r"Twig\Environment",
        ])
        .property("private SectionProviderInterface $sectionProvider")
        .property("private LoggedInAdminUserProviderInterface $loggedInAdminUserProvider")
        .property("private Environment $twig")
        .method(
            "__construct(\
                 SectionProviderInterface $sectionProvider, LoggedInAdminUserProviderInterface \
                 $loggedInAdminUserProvider, Environment $twig)",
            constructor,
        )
        .method("findTemplate(int $statusCode): ?string", find_template)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("sectionProvider", args[0].clone())?;
    this.set("loggedInAdminUserProvider", args[1].clone())?;
    this.set("twig", args[2].clone())?;
    Ok(Value::Null)
}

/// `findTemplate()`.
fn find_template(this: &Value, args: &[Value]) -> Outcome {
    let status_code = &args[0];
    let section = this.get("sectionProvider")?.call("getSection", &[])?;
    if section.is_a(r"Sylius\Bundle\AdminBundle\SectionResolver\AdminSection")
        && this
            .get("loggedInAdminUserProvider")?
            .call("hasUser", &[])?
            .is_truthy()
    {
        let mut template = php::sprintf(&[
            &Value::from("@SyliusAdmin/errors/error%s.html.twig"),
            status_code,
        ])?;
        if this
            .get("twig")?
            .call("getLoader", &[])?
            .call("exists", &[&template])?
            .is_truthy()
        {
            return Ok(template);
        }
        template = "@SyliusAdmin/errors/error.html.twig".into();
        if this
            .get("twig")?
            .call("getLoader", &[])?
            .call("exists", &[&template])?
            .is_truthy()
        {
            return Ok(template);
        }
    }
    Ok(Value::Null)
}
