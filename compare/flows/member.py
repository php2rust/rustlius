"""A customer with an account buys two products: the address book, another shipping address, a coupon, a wrong
coupon, another shipping method and payment method, and a second payment on the order page."""

A = "sylius_shop:product:add_to_cart_form"
F = "sylius_shop_add_to_cart"
C = "sylius_shop:cart:form"
H = "sylius_shop:checkout:address:form"
B = "sylius_shop:checkout:address:address_book"
P = "sylius_shop_checkout_address"
ADDRESS = {
    "firstName": "Lynn",
    "lastName": "Hoppe",
    "street": "2 Side Street",
    "countryCode": "US",
    "city": "Boise",
    "postcode": "83701",
}
SHIPPING = {f"{P}[shippingAddress][{k}]": v for k, v in ADDRESS.items()}
BILLING = {
    f"{P}[billingAddress][{k}]": v
    for k, v in (ADDRESS | {"countryCode": "DE", "city": "Berlin", "postcode": "10115"}).items()
}
S = "sylius_shop_checkout_select_shipping"
M = "sylius_shop_checkout_select_payment"
STEPS = [
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "shop@example.com", "_password": "sylius"}),
    ("follow",),
    ("get", "/en_US/products/radiant-rays-cap"),
    ("live", A, {F + ".cartItem.quantity": "2"}, "addToCart"),
    ("get", "/en_US/products/apollo-t-shirt"),
    ("live", A, {F + ".cartItem.quantity": "1"}, "addToCart"),
    ("get", "/en_US/cart/"),
    ("live", C, {"sylius_shop_cart.promotionCoupon": "CHRISTMAS_SALE"}),
    ("get", "/en_US/cart/"),
    ("get", "/en_US/checkout/address"),
    ("live", H, {f"{P}.differentBillingAddress": True}),
    ("live", H, {f"{P}.billingAddress.countryCode": "US"}),
    ("live", H, {}, "addressFieldUpdated", {"addressId": 33, "field": "billingAddress"}),
    ("live", H, {}, "addressFieldUpdated", {"addressId": 999999, "field": "billingAddress"}),
    ("live", B, {"addressId": "33"}),
    ("get", "/en_US/checkout/address"),
    ("submit", P, BILLING | SHIPPING | {f"{P}[differentShippingAddress]": "1", f"{P}[shippingAddress][city]": ""}),
    ("submit", P, BILLING | SHIPPING | {f"{P}[differentShippingAddress]": "1"}),
    ("follow",),
    ("get", "/en_US/checkout/address"),
    ("submit", P, BILLING | {f"{P}[differentShippingAddress]": None}),
    ("follow",),
    ("submit", S, {f"{S}[shipments][0][method]": "nothing"}),
    ("submit", S, {f"{S}[shipments][0][method]": "dhl_express"}),
    ("follow",),
    ("submit", M, {f"{M}[payments][0][method]": "nothing"}),
    ("submit", M, {f"{M}[payments][0][method]": "bank_transfer"}),
    ("follow",),
    ("get", "/en_US/checkout/select-payment"),
    ("get", "/en_US/checkout/complete"),
    ("submit", "sylius_checkout_complete", {}),
    ("follow",),
    ("follow",),
    ("follow",),
    ("follow",),
    ("get", "/en_US/order/thank-you"),
    ("get", "/en_US/order/{TOKEN}"),
    (
        "submit",
        "sylius_checkout_select_payment",
        {"sylius_checkout_select_payment[payments][0][method]": "cash_on_delivery"},
    ),
    ("follow",),
    ("follow",),
    ("follow",),
    ("follow",),
    ("get", "/en_US/account/orders/"),
    ("get", "/en_US/account/dashboard"),
    ("get", "/en_US/order/{TOKEN}/pay"),
    ("get", "/en_US/order/nothing/pay"),
    ("get", "/en_US/order/nothing"),
    ("get", "/en_US/order/after-pay"),
    ("get", "/en_US/order/after-pay/nothing"),
    ("get", "/en_US/order/after-pay?payum_token=nothing"),
    ("get", "/payment/capture/nothing"),
    ("get", "/payment/notify/nothing"),
    ("get", "/payment/notify/unsafe/offline"),
    ("get", "/payment/authorize/nothing"),
    ("get", "/en_US/payment-request/pay/nothing"),
    ("get", "/en_US/payment-request/pay/1f2068be-a1b6-6604-a1cf-7b10026e081f"),
    ("get", "/en_US/order/after-pay/1f2068be-a1b6-6604-a1cf-7b10026e081f"),
    ("post", "/payment-methods/cash_on_delivery", {"a": "b"}),
    ("post", "/payment-methods/nothing", {"a": "b"}),
    ("post", "/payment-requests/1f2068be-a1b6-6604-a1cf-7b10026e081f", {"a": "b"}),
    ("get", "/en_US/checkout/complete"),
]
