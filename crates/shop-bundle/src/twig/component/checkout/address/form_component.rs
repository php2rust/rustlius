//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Checkout/Address/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Checkout\Address\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Component\Addressing\Model\AddressInterface",
            r"Sylius\Component\Core\Model\CustomerInterface",
            r"Sylius\Component\Core\Repository\AddressRepositoryInterface",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Component\Customer\Context\CustomerContextInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\Form\FormInterface",
        ])
        .property("bool $emailExists = false")
        .property("protected readonly CustomerContextInterface $customerContext")
        .property("protected readonly UserRepositoryInterface $shopUserRepository")
        .property("protected readonly ?AddressRepositoryInterface $addressRepository")
        .property("protected readonly ?iterable $addressFormValuesModifiers")
        .method(
            "__construct(\
                 OrderRepositoryInterface $repository, FormFactoryInterface $formFactory, \
                 string $resourceClass, string $formClass, CustomerContextInterface \
                 $customerContext, UserRepositoryInterface $shopUserRepository, \
                 ?AddressRepositoryInterface $addressRepository = null, ?iterable \
                 $addressFormValuesModifiers = null)",
            constructor,
        )
        .method("checkEmailExist(): void", check_email_exist)
        .method(
            "addressFieldUpdated(mixed $addressId, string $field): void",
            address_field_updated,
        )
        .method(
            "protected instantiateForm(): FormInterface",
            instantiate_form,
        )
        .method(
            "private findAddressAvailableToCustomer(\
                 CustomerInterface $customer, mixed $addressId): ?AddressInterface",
            find_address_available_to_customer,
        )
        .method(
            "private createAddressArrayFromEntity(AddressInterface $address): array",
            create_address_array_from_entity,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute("$emailExists", "LiveProp", &[])
        .attribute(
            "checkEmailExist",
            "PreReRender",
            &[("priority", (-100_i64).into())],
        )
        .attribute(
            "addressFieldUpdated",
            "LiveListener",
            &[("0", "sylius:shop:address-updated".into())],
        )
        .attribute("addressFieldUpdated($addressId)", "LiveArg", &[])
        .attribute("addressFieldUpdated($field)", "LiveArg", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerContext", args[4].clone())?;
    this.set("shopUserRepository", args[5].clone())?;
    this.set("addressRepository", args[6].clone())?;
    this.set("addressFormValuesModifiers", args[7].clone())?;
    let repository = &args[0];
    let form_factory = &args[1];
    let resource_class = &args[2];
    let form_class = &args[3];
    this.call(
        "initialize",
        &[repository, form_factory, resource_class, form_class],
    )?;
    if !this.get("addressRepository")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/shop-bundle"),
            &Value::from("2.2.10"),
            &Value::from(
                "Passing an instance of \"%s\" as the seventh argument to \"%s\" is deprecated \
                 and the argument will be removed in Sylius 3.0.",
            ),
            &Value::from(r"Sylius\Component\Core\Repository\AddressRepositoryInterface"),
            &Value::from(r"Sylius\Bundle\ShopBundle\Twig\Component\Checkout\Address\FormComponent"),
        ])?;
    }
    if this.get("addressFormValuesModifiers")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/shop-bundle"),
            &Value::from("2.2"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(r"Sylius\Bundle\ShopBundle\Modifier\AddressFormValuesModifierInterface"),
            &Value::from(r"Sylius\Bundle\ShopBundle\Twig\Component\Checkout\Address\FormComponent"),
        ])?;
    }
    Ok(Value::Null)
}

/// `checkEmailExist()`.
fn check_email_exist(this: &Value, _: &[Value]) -> Outcome {
    let email = this
        .get("formValues")?
        .item(&Value::from("customer"))?
        .item(&Value::from("email"))?;
    if !email.is_null() {
        this.set(
            "emailExists",
            Value::from(
                !this
                    .get("shopUserRepository")?
                    .call("findOneByEmail", &[&email])?
                    .is_null(),
            ),
        )?;
    }
    Ok(Value::Null)
}

/// `addressFieldUpdated()`.
fn address_field_updated(this: &Value, args: &[Value]) -> Outcome {
    let address_id = &args[0];
    let field = &args[1];
    let customer = this.get("customerContext")?.call("getCustomer", &[])?;
    if !customer.is_a(r"Sylius\Component\Core\Model\CustomerInterface") {
        return Ok(Value::Null);
    }
    let address = this.call("findAddressAvailableToCustomer", &[&customer, address_id])?;
    if address.is_null() {
        return Ok(Value::Null);
    }
    let new_address = if this.get("addressFormValuesModifiers")?.is_null() {
        this.call("createAddressArrayFromEntity", &[&address])?
    } else {
        let mut new_address = Value::from(PhpArray::new());
        for (_, modifier) in this.get("addressFormValuesModifiers")?.pairs()? {
            new_address = modifier.call("modify", &[&new_address, &address])?;
        }
        new_address
    };
    this.assign_item("formValues", &[Some(field.clone())], new_address.clone())?;
    Ok(Value::Null)
}

/// `instantiateForm()`.
fn instantiate_form(this: &Value, _: &[Value]) -> Outcome {
    this.get("formFactory")?.call(
        "create",
        &[
            &this.get("formClass")?,
            &this.get("resource")?,
            &Value::from(
                php_array!["customer" => this.get("customerContext")?.call("getCustomer", &[])?],
            ),
        ],
    )
}

/// `findAddressAvailableToCustomer()`.
fn find_address_available_to_customer(_: &Value, args: &[Value]) -> Outcome {
    let customer = &args[0];
    let address_id = &args[1];
    if !php::is_scalar(&[address_id])?.is_truthy() {
        return Ok(Value::Null);
    }
    for (_, address) in customer.call("getAddresses", &[])?.pairs()? {
        if same(
            &php::strval(&address.call("getId", &[])?)?,
            &php::strval(address_id)?,
        ) {
            return Ok(address);
        }
    }
    Ok(Value::Null)
}

/// `createAddressArrayFromEntity()`.
fn create_address_array_from_entity(_: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let mut new_address = Value::from(
        php_array!["firstName" => address.call("getFirstName", &[])?, "lastName" => address.call("getLastName", &[])?, "phoneNumber" => address.call("getPhoneNumber", &[])?, "company" => address.call("getCompany", &[])?, "countryCode" => address.call("getCountryCode", &[])?, "street" => address.call("getStreet", &[])?, "city" => address.call("getCity", &[])?, "postcode" => address.call("getPostcode", &[])?],
    );
    if !address.call("getProvinceCode", &[])?.is_null() {
        php::assign(
            &mut new_address,
            &[Some("provinceCode".into())],
            address.call("getProvinceCode", &[])?,
        )?;
    }
    if !address.call("getProvinceName", &[])?.is_null() {
        php::assign(
            &mut new_address,
            &[Some("provinceName".into())],
            address.call("getProvinceName", &[])?,
        )?;
    }
    Ok(new_address)
}
