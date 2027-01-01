//! `PaymentMethod`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Payment/Model/PaymentMethod.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Payment\Model\PaymentMethod";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Payment\Model\PaymentMethodInterface",
            "Stringable",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\ToggleableInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .uses(resource::model::toggleable::toggleable)
        .uses(resource::model::translatable::translatable)
        .alias("__construct", "initializeTranslationsCollection")
        .alias("getTranslation", "private doGetTranslation")
        .import(&[r"Sylius\Resource\Model\TranslationInterface"])
        .property("protected $id")
        .property("protected $code")
        .property("protected $environment")
        .property("protected $position")
        .property("protected ?GatewayConfigInterface $gatewayConfig = null")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .method("getName(): ?string", get_name)
        .method("setName(?string $name): void", set_name)
        .method("getDescription(): ?string", get_description)
        .method(
            "setDescription(?string $description): void",
            set_description,
        )
        .method("getInstructions(): ?string", get_instructions)
        .method(
            "setInstructions(?string $instructions): void",
            set_instructions,
        )
        .getter("getEnvironment(): ?string", "environment")
        .setter("setEnvironment(?string $environment): void", "environment")
        .getter("getPosition(): ?int", "position")
        .setter("setPosition(?int $position): void", "position")
        .getter(
            "getGatewayConfig(): ?GatewayConfigInterface",
            "gatewayConfig",
        )
        .setter(
            "setGatewayConfig(?GatewayConfigInterface $gatewayConfig): void",
            "gatewayConfig",
        )
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): PaymentMethodTranslationInterface",
            create_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationsCollection", &[])?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}

/// `getName()`.
fn get_name(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?.call("getName", &[])
}

/// `setName()`.
fn set_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("getTranslation", &[])?.call("setName", &[name])?;
    Ok(Value::Null)
}

/// `getDescription()`.
fn get_description(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?
        .call("getDescription", &[])
}

/// `setDescription()`.
fn set_description(this: &Value, args: &[Value]) -> Outcome {
    let description = &args[0];
    this.call("getTranslation", &[])?
        .call("setDescription", &[description])?;
    Ok(Value::Null)
}

/// `getInstructions()`.
fn get_instructions(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?
        .call("getInstructions", &[])
}

/// `setInstructions()`.
fn set_instructions(this: &Value, args: &[Value]) -> Outcome {
    let instructions = &args[0];
    this.call("getTranslation", &[])?
        .call("setInstructions", &[instructions])?;
    Ok(Value::Null)
}

/// `getTranslation()`.
fn get_translation(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let translation = this.call("doGetTranslation", &[locale])?;
    Ok(translation)
}

/// `createTranslation()`.
fn create_translation(_: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Sylius\Component\Payment\Model\PaymentMethodTranslation",
        &[],
    )
}
