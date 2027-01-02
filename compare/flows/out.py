STEPS = [
    ("get", "/en_US/login"),
    ("submit", "login-check", {"_username": "shop@example.com", "_password": "sylius"}),
    ("get", "/en_US/logout"),
]
