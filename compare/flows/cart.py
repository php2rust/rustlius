A = "sylius_shop:product:add_to_cart_form"
W = "sylius_shop:cart:widget"
C = "sylius_shop:cart:form"
F = "sylius_shop_add_to_cart"
STEPS = [
    ("get", "/en_US/products/radiant-rays-cap"),
    ("live", A, {F + ".cartItem.quantity": "3"}),
    ("live", A, {F + ".cartItem.quantity": "0"}, "addToCart"),
    ("live", A, {F + ".cartItem.quantity": "3"}, "addToCart"),
    ("get", "/en_US/cart/"),
    ("live", W, {}, "refreshCart"),
    ("live", C, {"sylius_shop_cart.items.0.quantity": "5"}),
    ("live", C, {"sylius_shop_cart.promotionCoupon": "nope"}),
    ("get", "/en_US/cart/"),
    ("get", "/en_US/products/apollo-t-shirt"),
    ("live", A, {F + ".cartItem.quantity": "2"}),
    ("live", A, {}, "addToCart"),
    ("get", "/en_US/cart/"),
    ("live", C, {}, "removeItem", {"index": 0}),
    ("get", "/en_US/cart/"),
    ("live", C, {}, "clearCart"),
    ("get", "/en_US/cart/"),
    ("live", W, {}, "nothing"),
    ("get", "/en_US/_components/sylius_shop:nothing"),
    ("get", "/en_US/_components/sylius_shop:cart:widget"),
]
