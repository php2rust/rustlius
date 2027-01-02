//! `HydraPrefixNameConverter`, which the object normalizer of Symfony gets
//! when the formats of the API have JSON-LD.
//!
//! Upstream: api-platform/hydra Serializer/HydraPrefixNameConverter.php

use php_class::prelude::*;

const HYDRA_PREFIX: &str = "hydra:";
const HAS_PREFIX: &str = "hydra_prefix";
const SIGNATURE: &str = "(string $propertyName, ?string $class = null, \
                         ?string $format = null, array $context = []): string";

/// Registers the class.
pub fn declare() {
    Class::new(r"ApiPlatform\Hydra\Serializer\HydraPrefixNameConverter")
        .implements(&[r"Symfony\Component\Serializer\NameConverter\NameConverterInterface"])
        .import(&[r"Symfony\Component\Serializer\NameConverter\NameConverterInterface"])
        .property("private NameConverterInterface $nameConverter")
        .property("private array $defaultContext")
        .method(
            "__construct(NameConverterInterface $nameConverter, array $defaultContext = [])",
            |this, args| {
                this.set("nameConverter", args[0].clone())?;
                this.set("defaultContext", args[1].clone())?;
                Ok(Value::Null)
            },
        )
        .method(&format!("normalize{SIGNATURE}"), normalize)
        .method(&format!("denormalize{SIGNATURE}"), |this, args| {
            let converter = this.get("nameConverter")?;
            converter.call("denormalize", &[&args[0], &args[1], &args[2], &args[3]])
        })
        .register();
}

/// `normalize()`.
fn normalize(this: &Value, args: &[Value]) -> Outcome {
    let context = php::array_replace(&[&this.get("defaultContext")?, &args[3]])?;
    let name = this
        .get("nameConverter")?
        .call("normalize", &[&args[0], &args[1], &args[2], &context])?;
    let has_prefix = context.item(&Value::from(HAS_PREFIX))?;
    let prefix = Value::from(HYDRA_PREFIX);
    if has_prefix.is_null()
        || same(&has_prefix, &Value::from(true))
        || !php::str_starts_with(&[&name, &prefix])?.is_truthy()
    {
        return Ok(name);
    }
    php::str_replace(&[&prefix, &Value::from(""), &name])
}
