//! `CurrencySetup`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Installer/Setup/CurrencySetup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Installer\Setup\CurrencySetup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Installer\Setup\CurrencySetupInterface"])
        .import(&[
            r"Sylius\Component\Currency\Model\CurrencyInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Symfony\Component\Console\Helper\QuestionHelper",
            r"Symfony\Component\Console\Input\InputInterface",
            r"Symfony\Component\Console\Output\OutputInterface",
        ])
        .property("private string $currency")
        .property("private RepositoryInterface $currencyRepository")
        .property("private FactoryInterface $currencyFactory")
        .method(
            "__construct(\
                 RepositoryInterface $currencyRepository, FactoryInterface $currencyFactory, \
                 string $currency = 'USD')",
            constructor,
        )
        .method(
            "setup(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): CurrencyInterface",
            setup,
        )
        .method(
            "private getCurrencyCodeFromUser(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): string",
            get_currency_code_from_user,
        )
        .method(
            "private getNewCurrencyCode(\
                 InputInterface $input, OutputInterface $output, QuestionHelper \
                 $questionHelper): string",
            get_new_currency_code,
        )
        .method(
            "private getCurrencyName(string $code): ?string",
            get_currency_name,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("currencyRepository", args[0].clone())?;
    this.set("currencyFactory", args[1].clone())?;
    let currency = &args[2];
    this.set("currency", php::trim(&[currency])?)?;
    Ok(Value::Null)
}

/// `setup()`.
fn setup(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let code = this.call("getCurrencyCodeFromUser", &[input, output, question_helper])?;
    let existing_currency = this.get("currencyRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => code.clone()])],
    )?;
    if !existing_currency.is_null() {
        return Ok(existing_currency);
    }
    let currency = this.get("currencyFactory")?.call("createNew", &[])?;
    currency.call("setCode", &[&code])?;
    this.get("currencyRepository")?.call("add", &[&currency])?;
    Ok(currency)
}

/// `getCurrencyCodeFromUser()`.
fn get_currency_code_from_user(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let mut code = this.call("getNewCurrencyCode", &[input, output, question_helper])?;
    let mut name = this.call("getCurrencyName", &[&code])?;
    while name.is_null() {
        output.call(
            "writeln",
            &[&php::sprintf(&[
                &Value::from(
                    "<comment>Currency with code <info>%s</info> could not be resolved.</comment>",
                ),
                &code,
            ])?],
        )?;
        code = this.call("getNewCurrencyCode", &[input, output, question_helper])?;
        name = this.call("getCurrencyName", &[&code])?;
    }
    output.call(
        "writeln",
        &[&php::sprintf(&[
            &Value::from("Adding <info>%s</info> currency."),
            &name,
        ])?],
    )?;
    Ok(code)
}

/// `getNewCurrencyCode()`.
fn get_new_currency_code(this: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    let output = &args[1];
    let question_helper = &args[2];
    let question = construct(
        r"Symfony\Component\Console\Question\Question",
        &[
            &php::sprintf(&[
                &Value::from("Currency (press enter to use %s): "),
                &this.get("currency")?,
            ])?,
            &this.get("currency")?,
        ],
    )?;
    php::trim(&[&question_helper.call("ask", &[input, output, &question])?])
}

/// `getCurrencyName()`.
fn get_currency_name(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    match php::attempt(|| intl::currency(&[code])) {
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
