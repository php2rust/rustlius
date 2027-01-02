//! The classes of the form component that the shop extends or makes: the
//! parents of its form types and the transformers of numbers.
//!
//! Upstream: symfony/form

use std::sync::{Arc, LazyLock};

use php_class::prelude::*;
use php_class::service::register_constructor;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::exception::to_thrown;
use symfony_doctrine_bridge::form::data_transformer::CollectionToArrayTransformer;
use symfony_form::data_transformer_interface::DataTransformerRef;
use symfony_form::dependency_injection::services::register_classes;
use symfony_form::objects::transformer::{transformer_of, transformer_value};
use symfony_form::reversed_transformer::ReversedTransformer;

const TYPE: &str = r"Symfony\Component\Form\AbstractType";
const EXTENSION: &str = r"Symfony\Component\Form\AbstractTypeExtension";
const FORM_TYPE: &str = r"Symfony\Component\Form\Extension\Core\Type\FormType";
const TRANSFORMER: &str = r"Symfony\Component\Form\DataTransformerInterface";
const MONEY: &str =
    r"Symfony\Component\Form\Extension\Core\DataTransformer\MoneyToLocalizedStringTransformer";
const PERCENT: &str =
    r"Symfony\Component\Form\Extension\Core\DataTransformer\PercentToLocalizedStringTransformer";
const COLLECTION: &str =
    r"Symfony\Bridge\Doctrine\Form\DataTransformer\CollectionToArrayTransformer";
const REVERSED: &str = r"Symfony\Component\Form\ReversedTransformer";
const CALLBACK: &str = r"Symfony\Component\Form\CallbackTransformer";
const ERROR: &str = r"Symfony\Component\Form\FormError";
const UNEXPECTED_TYPE: &str = r"Symfony\Component\Form\Exception\UnexpectedTypeException";

/// The classes of the form component that its port can make.
static FORM: LazyLock<ClassRegistry> = LazyLock::new(|| {
    let mut registry = ClassRegistry::new();
    register_classes(&mut registry);
    registry
});

/// Registers the classes.
pub fn declare() {
    for (class, interface) in [
        (TYPE, r"Symfony\Component\Form\FormTypeInterface"),
        (
            EXTENSION,
            r"Symfony\Component\Form\FormTypeExtensionInterface",
        ),
    ] {
        let class = Class::new(class)
            .implements(&[interface])
            .method("configureOptions($resolver): void", nothing)
            .method("buildForm($builder, array $options): void", nothing)
            .method("buildView($view, $form, array $options): void", nothing)
            .method("finishView($view, $form, array $options): void", nothing);
        if interface.ends_with("FormTypeInterface") {
            class.method("getParent(): ?string", |_, _| Ok(FORM_TYPE.into()))
        } else {
            class
        }
        .register();
    }
    number_transformer(
        MONEY,
        "__construct(?int $scale = 2, ?bool $grouping = true, \
         ?int $roundingMode = 6, ?int $divisor = 1, ?string $locale = null, \
         string $input = 'float')",
    );
    number_transformer(
        PERCENT,
        "__construct(?int $scale = null, ?string $type = null, \
         int $roundingMode = 6, bool $html5Format = false)",
    );
    register_constructor(COLLECTION, |_| {
        let transformer: DataTransformerRef = Arc::new(CollectionToArrayTransformer);
        Ok(transformer_value(COLLECTION, &transformer))
    });
    register_constructor(CALLBACK, |arguments| port_object(CALLBACK, arguments));
    register_constructor(ERROR, |arguments| port_object(ERROR, arguments));
    register_constructor(REVERSED, reversed_transformer);
    register_constructor(UNEXPECTED_TYPE, unexpected_type);
}

/// A method of the abstract classes that does nothing.
#[expect(clippy::unnecessary_wraps, reason = "the type of a method")]
const fn nothing(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// A transformer of numbers that a class of the shop extends: an object of
/// the port does its work.
fn number_transformer(class: &'static str, constructor: &str) {
    Class::new(class)
        .implements(&[TRANSFORMER])
        .property("private object $transformer")
        .method(constructor, move |this, arguments| {
            this.set("transformer", port_object(class, arguments)?)?;
            Ok(Value::Null)
        })
        .method("transform(mixed $value): string", |this, arguments| {
            this.get("transformer")?.call("transform", &[&arguments[0]])
        })
        .method(
            "reverseTransform(mixed $value): int|float|null",
            |this, arguments| {
                this.get("transformer")?
                    .call("reverseTransform", &[&arguments[0]])
            },
        )
        .register();
}

/// `new $class(...$arguments)` of the port.
fn port_object(class: &str, arguments: &[Value]) -> Outcome {
    let constructor = FORM
        .class(class)
        .and_then(|class| class.constructor.clone());
    let arguments = PhpArray::list(arguments.iter().cloned());
    constructor.map_or(Ok(Value::Null), |constructor| {
        constructor.call(&arguments).map_err(to_thrown)
    })
}

/// `new UnexpectedTypeException($value, $expectedType)`.
fn unexpected_type(arguments: &[Value]) -> Outcome {
    let expected = arguments[1].text()?;
    let given = arguments[0].debug_type();
    let message = format!("Expected argument of type \"{expected}\", \"{given}\" given");
    Ok(php::caught(Thrown::new(UNEXPECTED_TYPE, message, 0)))
}

/// `new ReversedTransformer($reversedTransformer)`.
fn reversed_transformer(arguments: &[Value]) -> Outcome {
    let given = arguments.first().unwrap_or(&Value::Null);
    let Some(transformer) = transformer_of(given) else {
        let message = format!(
            "{REVERSED}::__construct(): Argument #1 ($reversedTransformer) must be of type \
             {TRANSFORMER}, {} given",
            given.debug_type()
        );
        return Err(Thrown::new("TypeError", message, 0));
    };
    let reversed: DataTransformerRef = Arc::new(ReversedTransformer::new(transformer));
    Ok(transformer_value(REVERSED, &reversed))
}
