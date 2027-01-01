//! `FunctionArgumentsFilter`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Reflection/Filter/FunctionArgumentsFilter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Reflection\Filter\FunctionArgumentsFilter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&["ReflectionFunctionAbstract"])
        .method(
            "static filter(\
                 ReflectionFunctionAbstract $reflectionFunction, array $arguments): array",
            filter,
        )
        .method(
            "private static getFunctionArguments(\
                 ReflectionFunctionAbstract $reflectionFunction): array",
            get_function_arguments,
        )
        .register();
}

/// `filter()`.
fn filter(this: &Value, args: &[Value]) -> Outcome {
    let reflection_function = &args[0];
    let arguments = &args[1];
    let repository_arguments = this.call("getFunctionArguments", &[reflection_function])?;
    let allowed = php::array_intersect_key(&[&repository_arguments, arguments])?;
    php::array_intersect_key(&[
        arguments,
        &php::array_flip(&[&php::array_keys(&[&allowed])?])?,
    ])
}

/// `getFunctionArguments()`.
fn get_function_arguments(_: &Value, args: &[Value]) -> Outcome {
    let reflection_function = &args[0];
    let mut arguments = Value::from(PhpArray::new());
    for (_, param) in reflection_function.call("getParameters", &[])?.pairs()? {
        php::assign(&mut arguments, &[Some(param.get("name")?)], Value::Null)?;
    }
    Ok(arguments)
}
