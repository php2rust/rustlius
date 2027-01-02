R = "sylius_shop_customer_registration"


def reg(email, **k):
    d = {
        f"{R}[firstName]": "Anna",
        f"{R}[lastName]": "Example",
        f"{R}[email]": email,
        f"{R}[user][plainPassword][first]": "secret12",
        f"{R}[user][plainPassword][second]": "secret12",
    }
    d.update({f"{R}[{a}]" if "[" not in a else R + a: b for a, b in k.items()})
    return d


bad = reg("no-mail")
bad[f"{R}[user][plainPassword][second]"] = "other"
bad[f"{R}[firstName]"] = ""
STEPS = [
    ("get", "/en_US/register"),
    ("submit", R, bad),
    ("submit", R, reg("shop@example.com")),
    ("submit", R, reg("anna.example@example.com")),
    ("follow",),
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "anna.example@example.com", "_password": "secret12"}),
    ("follow",),
    ("get", "/en_US/account/dashboard"),
    ("get", "/en_US/forgotten-password"),
    (
        "submit",
        "sylius_user_request_password_reset",
        {"sylius_user_request_password_reset[email]": "shop@example.com"},
    ),
    ("follow",),
    ("get", "/en_US/verify/nothing"),
    ("follow",),
    ("get", "/en_US/forgotten-password/nothing"),
    ("get", "/en_US/contact/"),
    (
        "submit",
        "sylius_shop_contact",
        {"sylius_shop_contact[email]": "x", "sylius_shop_contact[message]": ""},
    ),
    (
        "submit",
        "sylius_shop_contact",
        {
            "sylius_shop_contact[email]": "a@example.com",
            "sylius_shop_contact[message]": "Hello <b>",
        },
    ),
    ("follow",),
]
