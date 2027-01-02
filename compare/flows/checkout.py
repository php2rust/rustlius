"""A guest buys a cap: each step of the checkout with wrong and right input, then the offline payment."""

A = "sylius_shop:product:add_to_cart_form"
F = "sylius_shop_add_to_cart"
P = "sylius_shop_checkout_address"
ADDRESS = {
    "firstName": "Ada",
    "lastName": "Guest",
    "company": "Shop & Co",
    "street": "1 Main Street",
    "countryCode": "DE",
    "city": "Berlin",
    "postcode": "10115",
    "phoneNumber": "123456789",
}
RIGHT = {f"{P}[billingAddress][{k}]": v for k, v in ADDRESS.items()} | {
    f"{P}[customer][email]": "ada.guest@example.com"
}
STEPS = [
    ("get", "/en_US/checkout/"),
    ("get", "/en_US/checkout/address"),
    ("follow",),
    ("get", "/en_US/products/radiant-rays-cap"),
    ("live", A, {F + ".cartItem.quantity": "2"}, "addToCart"),
    ("get", "/en_US/checkout/"),
    ("follow",),
    ("submit", P, {}),
    ("submit", P, {f"{P}[customer][email]": "no address"}),
    ("submit", P, RIGHT),
    ("follow",),
    ("get", "/en_US/checkout/complete"),
    ("get", "/en_US/checkout/select-shipping"),
    ("submit", "sylius_shop_checkout_select_shipping", {}),
    ("follow",),
    ("submit", "sylius_shop_checkout_select_payment", {}),
    ("follow",),
    ("submit", "sylius_checkout_complete", {"sylius_checkout_complete[notes]": "Ring <twice>"}),
    ("follow",),
    ("follow",),
    ("follow",),
    ("follow",),
    ("get", "/en_US/order/{TOKEN}"),
    (
        "submit",
        "sylius_checkout_select_payment",
        {"sylius_checkout_select_payment[payments][0][method]": "nothing"},
    ),
    (
        "submit",
        "sylius_checkout_select_payment",
        {"sylius_checkout_select_payment[payments][0][method]": "bank_transfer"},
    ),
    ("follow",),
    ("follow",),
    ("follow",),
    ("follow",),
    ("get", "/en_US/order/thank-you"),
    ("get", "/en_US/cart/"),
]
