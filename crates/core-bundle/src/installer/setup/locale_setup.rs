//! `LocaleSetup`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Installer/Setup/LocaleSetup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Installer\Setup\LocaleSetup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Installer\Setup\LocaleSetupInterface"])
        .import(&[
            r"Sylius\Component\Locale\Model\LocaleInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Symfony\Component\Console\Helper\QuestionHelper",
            r"Symfony\Component\Console\Input\InputInterface",
            r"Symfony\Component\Console\Output\OutputInterface",
            r"Symfony\Component\Filesystem\Filesystem",
        ])
        .property("private RepositoryInterface $localeRepository")
        .property("private FactoryInterface $localeFactory")
        .property("private string $locale")
        .property("private Filesystem $filesystem")
        .property("private string $localeParameterFilePath")
        .method(
            "__construct(\
                 RepositoryInterface $localeRepository, FactoryInterface $localeFactory, string \
                 $locale, Filesystem $filesystem, string $localeParameterFilePath = \
                 'config/parameters.yaml')",
            constructor,
        )
        .method(
            "setup(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): LocaleInterface",
            setup,
        )
        .method(
            "private getLanguageCodeFromUser(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): string",
            get_language_code_from_user,
        )
        .method(
            "private getNewLanguageCode(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): string",
            get_new_language_code,
        )
        .method(
            "private getLanguageName(string $code): ?string",
            get_language_name,
        )
        .method(
            "private updateLocaleParameter(string $code, OutputInterface $output): void",
            update_locale_parameter,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeRepository", args[0].clone())?;
    this.set("localeFactory", args[1].clone())?;
    this.set("locale", args[2].clone())?;
    this.set("filesystem", args[3].clone())?;
    this.set("localeParameterFilePath", args[4].clone())?;
    let locale = &args[2];
    this.set("locale", php::trim(&[locale])?)?;
    Ok(Value::Null)
}

/// `setup()`.
fn setup(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let code = this.call("getLanguageCodeFromUser", &[input, output, question_helper])?;
    output.call(
        "writeln",
        &[&php::sprintf(&[
            &Value::from("Adding <info>%s</info> locale."),
            &code,
        ])?],
    )?;
    let existing_locale = this.get("localeRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => code.clone()])],
    )?;
    if !existing_locale.is_null() {
        return Ok(existing_locale);
    }
    let locale = this.get("localeFactory")?.call("createNew", &[])?;
    locale.call("setCode", &[&code])?;
    this.get("localeRepository")?.call("add", &[&locale])?;
    Ok(locale)
}

/// `getLanguageCodeFromUser()`.
fn get_language_code_from_user(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let mut code = this.call("getNewLanguageCode", &[input, output, question_helper])?;
    let mut name = this.call("getLanguageName", &[&code])?;
    while name.is_null() {
        output.call(
            "writeln",
            &[&php::sprintf(&[
                &Value::from(
                    "<comment>Language with code <info>%s</info> could not be resolved.</comment>",
                ),
                &code,
            ])?],
        )?;
        code = this.call("getNewLanguageCode", &[input, output, question_helper])?;
        name = this.call("getLanguageName", &[&code])?;
    }
    this.call("updateLocaleParameter", &[&code, output])?;
    output.call(
        "writeln",
        &[&php::sprintf(&[
            &Value::from("Adding <info>%s</info> Language."),
            &name,
        ])?],
    )?;
    Ok(code)
}

/// `getNewLanguageCode()`.
fn get_new_language_code(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let question = construct(
        r"Symfony\Component\Console\Question\Question",
        &[
            &php::concat(&[
                &Value::from("Language (press enter to use "),
                &this.get("locale")?,
                &Value::from("): "),
            ])?,
            &this.get("locale")?,
        ],
    )?;
    php::trim(&[&question_helper.call("ask", &[input, output, &question])?])
}

/// `getLanguageName()`.
fn get_language_name(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    match php::attempt(|| intl::language(&[code])) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Intl\Exception\MissingResourceException"],
            ) =>
        {
            Ok(Value::Null)
        }
        Err(thrown) => Err(thrown),
    }
}

/// `updateLocaleParameter()`.
fn update_locale_parameter(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let output = &args[1];
    if !this
        .get("filesystem")?
        .call("exists", &[&this.get("localeParameterFilePath")?])?
        .is_truthy()
        || !php::is_writable(&[&this.get("localeParameterFilePath")?])?.is_truthy()
    {
        output.call(
            "writeln",
            &[&Value::from(
                "<info>You may also need to add this locale into config/parameters.yaml \
                 configuration.</info>",
            )],
        )?;
        return Ok(Value::Null);
    }
    let mut content = call_static(
        r"Symfony\Component\Yaml\Yaml",
        "parseFile",
        &[&this.get("localeParameterFilePath")?],
    )?;
    php::assign(
        &mut content,
        &[Some("parameters".into()), Some("locale".into())],
        code.clone(),
    )?;
    this.get("filesystem")?.call(
        "dumpFile",
        &[
            &this.get("localeParameterFilePath")?,
            &call_static(r"Symfony\Component\Yaml\Yaml", "dump", &[&content])?,
        ],
    )?;
    Ok(Value::Null)
}
