"""The actions on orders, payments, shipments, reviews and accounts."""

STEPS = [
    ("get", "/admin/login"),
    ("submit", "login-check", {"_username": "sylius", "_password": "sylius"}),
    # An order is paid, sent and paid back.
    ("get", "/admin/orders/1"),
    ("submit", "action=/admin/orders/1/payments/1/complete ", {}),
    ("follow",),
    ("submit", "action=/admin/orders/1/shipment/1/ship ", {"sylius_admin_shipment_ship[tracking]": "TRACK-1"}),
    ("follow",),
    ("link", "/admin/orders/1/resend-confirmation-email"),
    ("follow",),
    ("link", "/admin/shipments/1/resend-confirmation-email"),
    ("follow",),
    ("submit", "action=/admin/orders/1/payments/1/refund ", {}),
    ("follow",),
    ("get", "/admin/orders/1/history"),
    # Another order is cancelled.
    ("get", "/admin/orders/2"),
    ("submit", "action=/admin/orders/2/cancel ", {}),
    ("follow",),
    ("post", "/admin/orders/2/cancel", {"_method": "PUT", "_csrf_token": "wrong"}),
    # The lists of payments and shipments have the same actions.
    ("get", "/admin/payments/"),
    ("submit", "action=/admin/payments/19/complete ", {}),
    ("follow",),
    ("get", "/admin/shipments/"),
    ("submit", "action=/admin/shipments/18/ship ", {"sylius_admin_shipment_ship[tracking]": "TRACK-3"}),
    ("follow",),
    # The address of an order.
    ("get", "/admin/orders/5/edit"),
    ("submit", "name=sylius_admin_order ", {"sylius_admin_order[shippingAddress][city]": ""}),
    ("submit", "name=sylius_admin_order ", {"sylius_admin_order[shippingAddress][city]": "New Town"}),
    ("follow",),
    # Reviews.
    ("get", "/admin/product-reviews/"),
    ("submit", "action=/admin/product-review/3/accept ", {}),
    ("follow",),
    ("submit", "action=/admin/product-review/5/reject ", {}),
    ("follow",),
    # The archive.
    ("get", "/admin/promotions/"),
    ("submit", "action=/admin/promotions/1/archive ", {}),
    ("follow",),
    ("get", "/admin/shipping-methods/"),
    ("submit", "action=/admin/shipping-methods/1/archive ", {}),
    ("follow",),
    # Order of the variants and of the products of a taxon.
    ("get", "/admin/products/43/variants/"),
    # The account of a customer.
    ("get", "/admin/impersonate/shop@example.com"),
    ("follow",),
    ("get", "/admin/customers/1"),
    ("submit", "action=/admin/shop-user/1?customerId=1 ", {}),
    ("follow",),
    # A new password.
    ("get", "/admin/logout"),
    ("follow",),
    ("get", "/admin/forgotten-password"),
    ("submit", "forgotten-password", {"sylius_admin_request_password_reset[email]": "nobody@example.com"}),
    ("follow",),
    ("get", "/admin/forgotten-password"),
    ("submit", "forgotten-password", {"sylius_admin_request_password_reset[email]": "sylius@example.com"}),
    ("follow",),
    ("mail", "/admin/forgotten-password/"),
]
