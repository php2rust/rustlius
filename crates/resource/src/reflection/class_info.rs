//! `ClassInfoTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Reflection/ClassInfoTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn class_info(class: Class) -> Class {
    class
        .method(
            "private getObjectClass(object $object): string",
            get_object_class,
        )
        .method(
            "private getRealClassName(string $className): string",
            get_real_class_name,
        )
}

/// `getObjectClass()`.
fn get_object_class(this: &Value, args: &[Value]) -> Outcome {
    let object = &args[0];
    this.call("getRealClassName", &[&php::class_of(object)])
}

/// `getRealClassName()`.
fn get_real_class_name(_: &Value, args: &[Value]) -> Outcome {
    let mut class_name = args[0].clone();
    let un_proxied_class_name;
    let position_cg = php::strrpos(&[&class_name, &Value::from(r"\__CG__\")])?;
    let position_pm = php::strrpos(&[&class_name, &Value::from(r"\__PM__\")])?;
    if same(&Value::from(false), &position_cg) && same(&Value::from(false), &position_pm) {
        return Ok(class_name);
    }
    if !same(&Value::from(false), &position_cg) {
        un_proxied_class_name =
            php::substr(&[&class_name, &ops::add(&position_cg, &Value::from(8))?])?;
        assert::class_exists(&[&un_proxied_class_name])?;
        return Ok(un_proxied_class_name);
    }
    class_name = php::ltrim(&[&class_name, &Value::from(r"\")])?;
    un_proxied_class_name = php::substr(&[
        &class_name,
        &ops::add(&Value::from(8), &position_pm)?,
        &ops::sub(
            &php::strrpos(&[&class_name, &Value::from(r"\")])?,
            &ops::add(&position_pm, &Value::from(8))?,
        )?,
    ])?;
    assert::class_exists(&[&un_proxied_class_name])?;
    Ok(un_proxied_class_name)
}
