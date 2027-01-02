R = "sylius_shop_product_review"


def r(**k):
    return {f"{R}[{a}]": b for a, b in k.items()}


U = "/en_US/products/adventurous-aurora-cap/reviews/new"
STEPS = [
    ("get", U),
    ("submit", R, r(title="", comment="")),
    ("submit", R, r(title="Good", comment="A <b>good</b> cap", rating="4")),
    (
        "submit",
        R,
        {
            **r(title="Good", comment="A <b>good</b> cap", rating="4"),
            f"{R}[author][email]": "anna@example.com",
        },
    ),
    ("follow",),
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "shop@example.com", "_password": "sylius"}),
    ("get", U),
    ("submit", R, r(title="Very good", comment="Nice", rating="5")),
    ("follow",),
    ("get", "/en_US/products/adventurous-aurora-cap/reviews/"),
]
