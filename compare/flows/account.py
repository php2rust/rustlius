P = "sylius_shop_customer_profile"
W = "sylius_shop_change_password"
A = "sylius_shop_address"


def adr(**k):
    d = dict(
        firstName="John",
        lastName="Doe",
        company="",
        street="Main 1",
        countryCode="US",
        city="Springfield",
        postcode="12345",
        phoneNumber="",
    )
    d.update(k)
    return {f"{A}[{a}]": b for a, b in d.items()}


def pw(a, b, c):
    return {
        f"{W}[currentPassword]": a,
        f"{W}[newPassword][first]": b,
        f"{W}[newPassword][second]": c,
    }


STEPS = [
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "shop@example.com", "_password": "sylius"}),
    ("get", "/en_US/account/profile/edit"),
    ("submit", P, {f"{P}[firstName]": "J", f"{P}[email]": "x", f"{P}[birthday]": "2030-01-01"}),
    (
        "submit",
        P,
        {
            f"{P}[firstName]": "Johnny",
            f"{P}[email]": "shop@example.com",
            f"{P}[lastName]": "Doe",
            f"{P}[birthday]": "1980-02-03",
            f"{P}[gender]": "m",
            f"{P}[phoneNumber]": "123 456",
        },
    ),
    ("follow",),
    ("get", "/en_US/account/profile/edit"),
    ("get", "/en_US/account/change-password"),
    ("submit", W, pw("wrong", "abcdef", "abcdef")),
    ("submit", W, pw("sylius", "abc", "abd")),
    ("submit", W, pw("sylius", "sylius1", "sylius1")),
    ("follow",),
    ("get", "/en_US/account/address-book/add"),
    ("submit", A, adr(firstName="", countryCode="")),
    ("submit", A, adr()),
    ("follow",),
    ("get", "/en_US/account/address-book/"),
    ("get", "/en_US/account/address-book/99999/edit"),
    ("get", "/en_US/account/orders/"),
    ("get", "/en_US/account/orders/nothing"),
    ("get", "/en_US/logout"),
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "shop@example.com", "_password": "sylius1"}),
    ("follow",),
]
