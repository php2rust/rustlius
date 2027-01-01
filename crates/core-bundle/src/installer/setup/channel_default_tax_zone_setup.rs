//! `ChannelDefaultTaxZoneSetup`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Installer/Setup/ChannelDefaultTaxZoneSetup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Installer\Setup\ChannelDefaultTaxZoneSetup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\CoreBundle\Installer\Setup\ChannelDefaultTaxZoneSetupInterface",
        ])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Console\Helper\QuestionHelper",
            r"Symfony\Component\Console\Input\InputInterface",
            r"Symfony\Component\Console\Output\OutputInterface",
        ])
        .property("private RepositoryInterface $channelRepository")
        .property("private ObjectManager $channelManager")
        .method(
            "__construct(RepositoryInterface $channelRepository, ObjectManager $channelManager)",
            constructor,
        )
        .method(
            "setup(\
                 ZoneInterface $zone, InputInterface $input, OutputInterface $output, \
                 QuestionHelper $questionHelper): void",
            setup,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelRepository", args[0].clone())?;
    this.set("channelManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `setup()`.
fn setup(this: &Value, args: &[Value]) -> Outcome {
    let zone = &args[0];
    let input = &args[1];
    let output = &args[2];
    let question_helper = &args[3];
    let channel = this
        .get("channelRepository")?
        .call("findOneBy", &[&Value::from(PhpArray::new())])?;
    if channel.is_null() {
        return Ok(Value::Null);
    }
    let question = construct(
        r"Symfony\Component\Console\Question\ConfirmationQuestion",
        &[
            &Value::from("Assign created zone as default tax zone? (yes/no) [no]: "),
            &Value::from(false),
        ],
    )?;
    if !question_helper
        .call("ask", &[input, output, &question])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    channel.call("setDefaultTaxZone", &[zone])?;
    this.get("channelManager")?.call("flush", &[])?;
    Ok(Value::Null)
}
