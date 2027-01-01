//! `FlashBagProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Provider/FlashBagProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpFoundation\Session\Flash\FlashBagInterface",
            r"Symfony\Component\HttpFoundation\Session\SessionInterface",
        ])
        .method(
            "static getFlashBag(\
                 FlashBagInterface|RequestStack|SessionInterface \
                 $requestStackSessionOrFlashBag): FlashBagInterface",
            get_flash_bag,
        )
        .register();
}

/// `getFlashBag()`.
fn get_flash_bag(_: &Value, args: &[Value]) -> Outcome {
    let request_stack_session_or_flash_bag = &args[0];
    if request_stack_session_or_flash_bag
        .is_a(r"Symfony\Component\HttpFoundation\Session\Flash\FlashBagInterface")
    {
        return Ok(request_stack_session_or_flash_bag.clone());
    }
    if request_stack_session_or_flash_bag
        .is_a(r"Symfony\Component\HttpFoundation\Session\SessionInterface")
    {
        let flash_bag =
            request_stack_session_or_flash_bag.call("getBag", &[&Value::from("flashes")])?;
        assert::is_instance_of(&[
            &flash_bag,
            &Value::from(r"Symfony\Component\HttpFoundation\Session\Flash\FlashBagInterface"),
        ])?;
        return Ok(flash_bag);
    }
    let flash_bag = request_stack_session_or_flash_bag
        .call("getSession", &[])?
        .call("getBag", &[&Value::from("flashes")])?;
    assert::is_instance_of(&[
        &flash_bag,
        &Value::from(r"Symfony\Component\HttpFoundation\Session\Flash\FlashBagInterface"),
    ])?;
    Ok(flash_bag)
}
