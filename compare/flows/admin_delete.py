"""Deletes entities of each type, also those that others need. Run it after `admin_create`."""

STEPS = [
    ("get", "/admin/login"),
    ("submit", "login-check", {"_username": "sylius", "_password": "sylius"}),
]


def delete(path, *ids, many=()):
    """Deletes each entity with its button and then `many` with the selection."""
    for one in ids:
        STEPS.extend(
            [
                ("get", f"/admin/{path}/?limit=100"),
                ("submit", f"action=/admin/{path}/{one} ", {}),
                ("follow",),
            ]
        )
    if many:
        STEPS.extend(
            [
                ("get", f"/admin/{path}/?limit=100"),
                ("submit", f"action=/admin/{path}/bulk-delete ", {"ids[]": list(many)}),
                ("follow",),
            ]
        )


# The first number of each line is an entity that others need.
delete("channels", 1, 2)
delete("catalog-promotions", "winter", "cheap")
delete("promotions", 1, 4, many=(2, 3))
delete("products", 1, many=(2, 88, 999))
delete("payment-methods", 1, 3, many=(2,))
delete("shipping-methods", 1, 4, many=(3,))
delete("shipping-categories", 1)
delete("zones", 1, 2)
delete("product-attributes", 1, 15, many=(2, 3))
delete("product-options", 1, 5)
delete("product-association-types", 1, 2)
delete("exchange-rates", 1)
delete("tax-rates", 1, 3)
delete("tax-categories", 1, 3, many=(2,))
delete("customer-groups", 1, 3)
delete("users", 1, 3)
delete("locales", 1, 9)
delete("product-reviews", 1, many=(2, 3))
