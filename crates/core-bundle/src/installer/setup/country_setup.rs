//! `CountrySetup`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Installer/Setup/CountrySetup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Installer\Setup\CountrySetup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Installer\Setup\CountrySetupInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\CountryInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Symfony\Component\Console\Helper\QuestionHelper",
            r"Symfony\Component\Console\Input\InputInterface",
            r"Symfony\Component\Console\Output\OutputInterface",
        ])
        .property("private readonly FactoryInterface $countryFactory")
        .property("private readonly RepositoryInterface $countryRepository")
        .property("private string $country")
        .method(
            "__construct(\
                 FactoryInterface $countryFactory, RepositoryInterface $countryRepository, \
                 string $country = 'US')",
            constructor,
        )
        .method(
            "setup(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): CountryInterface",
            setup,
        )
        .method(
            "private getCountryCodeFromUser(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): string",
            get_country_code_from_user,
        )
        .method(
            "private getNewCountryCode(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): string",
            get_new_country_code,
        )
        .method(
            "private getCountryName(string $code): ?string",
            get_country_name,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("countryFactory", args[0].clone())?;
    this.set("countryRepository", args[1].clone())?;
    this.set("country", args[2].clone())?;
    let country = &args[2];
    this.set("country", php::trim(&[country])?)?;
    Ok(Value::Null)
}

/// `setup()`.
fn setup(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let code = this.call("getCountryCodeFromUser", &[input, output, question_helper])?;
    let existing_country = this.get("countryRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => code.clone()])],
    )?;
    if !existing_country.is_null() {
        return Ok(existing_country);
    }
    let country = this.get("countryFactory")?.call("createNew", &[])?;
    country.call("setCode", &[&code])?;
    country.call("setEnabled", &[&Value::from(true)])?;
    this.get("countryRepository")?.call("add", &[&country])?;
    Ok(country)
}

/// `getCountryCodeFromUser()`.
fn get_country_code_from_user(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let mut code = this.call("getNewCountryCode", &[input, output, question_helper])?;
    let mut name = this.call("getCountryName", &[&code])?;
    while name.is_null() {
        output.call(
            "writeln",
            &[&php::sprintf(&[
                &Value::from(
                    "<comment>Country with code <info>%s</info> could not be resolved.</comment>",
                ),
                &code,
            ])?],
        )?;
        code = this.call("getNewCountryCode", &[input, output, question_helper])?;
        name = this.call("getCountryName", &[&code])?;
    }
    output.call(
        "writeln",
        &[&php::sprintf(&[
            &Value::from("Adding <info>%s</info> country."),
            &name,
        ])?],
    )?;
    Ok(code)
}

/// `getNewCountryCode()`.
fn get_new_country_code(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let question = construct(
        r"Symfony\Component\Console\Question\Question",
        &[
            &php::sprintf(&[
                &Value::from("Country (press enter to use %s): "),
                &this.get("country")?,
            ])?,
            &this.get("country")?,
        ],
    )?;
    php::strtoupper(&[&php::trim(&[
        &question_helper.call("ask", &[input, output, &question])?
    ])?])
}

/// `getCountryName()`.
fn get_country_name(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    match php::attempt(|| intl::country(&[code])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Intl\Exception\MissingResourceException"],
            ) =>
        {
            return Ok(Value::Null);
        }
        Err(thrown) => return Err(thrown),
    }
}
