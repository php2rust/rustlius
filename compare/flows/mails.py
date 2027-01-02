"""The mails of the accounts, and the addresses in them. Start compare/mail_sink.py first, and set MAIL_FOLDER."""

R = "sylius_shop_customer_registration"
Q = "sylius_user_request_password_reset"
N = "sylius_user_reset_password"
C = "sylius_contact"


def new_password(first, second):
    return {f"{N}[password][first]": first, f"{N}[password][second]": second}


STEPS = [
    ("get", "/en_US/register"),
    (
        "submit",
        R,
        {
            f"{R}[firstName]": "Élise",
            f"{R}[lastName]": "O'Neill <x>",
            f"{R}[email]": "elise@example.com",
            f"{R}[phoneNumber]": "+49 30 1234",
            f"{R}[user][plainPassword][first]": "secret12",
            f"{R}[user][plainPassword][second]": "secret12",
        },
    ),
    ("follow",),
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "elise@example.com", "_password": "secret12"}),
    ("follow",),
    ("mail", "/en_US/verify/"),
    ("follow",),
    ("get", "/en_US/account/dashboard"),
    ("mail", "/en_US/verify/"),
    ("follow",),
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "elise@example.com", "_password": "secret12"}),
    ("follow",),
    ("get", "/en_US/account/dashboard"),
    ("get", "/en_US/logout"),
    ("get", "/en_US/forgotten-password"),
    ("submit", Q, {f"{Q}[email]": "nobody@example.com"}),
    ("follow",),
    ("get", "/en_US/forgotten-password"),
    ("submit", Q, {f"{Q}[email]": "elise@example.com"}),
    ("follow",),
    ("mail", "/en_US/forgotten-password/"),
    ("submit", N, new_password("a", "a")),
    ("submit", N, new_password("secret34", "other")),
    ("submit", N, new_password("secret34", "secret34")),
    ("follow",),
    ("mail", "/en_US/forgotten-password/"),
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "elise@example.com", "_password": "secret34"}),
    ("follow",),
    ("get", "/en_US/contact/"),
    ("submit", C, {f"{C}[email]": "elise@example.com", f"{C}[message]": "Hello <b>you</b>\né & more"}),
    ("follow",),
]
