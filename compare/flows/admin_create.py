"""A new entity of each type: first an empty form, then a correct one; then the entity goes away."""

STEPS = [
    ("get", "/admin/login"),
    ("submit", "login-check", {"_username": "sylius", "_password": "sylius"}),
]


def create(path, form, fields, new="new"):
    """An empty form, the correct form and the page that follows."""
    f = f"sylius_admin_{form}"
    STEPS.extend(
        [
            ("get", f"/admin/{path}/{new}"),
            ("submit", f"name={f} ", {}),
            ("submit", f"name={f} ", {f + k: v for k, v in fields.items()}),
            ("follow",),
        ]
    )


def delete(path, *ids):
    """Deletes one entity with its button and the others with the selection."""
    first, *others = ids
    STEPS.extend(
        [
            ("get", f"/admin/{path}/?limit=100"),
            ("submit", f"action=/admin/{path}/{first} ", {}),
            ("follow",),
        ]
    )
    if others:
        STEPS.extend([("submit", f"action=/admin/{path}/bulk-delete ", {"ids[]": others}), ("follow",)])


EN = "[translations][en_US]"
create("tax-categories", "tax_category", {"[code]": "books", "[name]": "Books", "[description]": "Read <b>more</b>"})
create(
    "tax-rates",
    "tax_rate",
    {
        "[code]": "books_us",
        "[name]": "Books tax",
        "[zone]": "US",
        "[category]": "books",
        "[amount]": "7.25",
        "[includedInPrice]": "1",
        "[startDate][date]": "2027-01-01",
        "[startDate][time]": "08:30",
    },
)
create("shipping-categories", "shipping_category", {"[code]": "heavy", "[name]": "Heavy"})
create(
    "shipping-methods",
    "shipping_method",
    {
        "[code]": "sea",
        "[zone]": "US",
        "[calculator]": "flat_rate",
        "[configuration][FASHION_WEB][amount]": "12.34",
        "[category]": "heavy",
        "[channels][]": ["FASHION_WEB"],
        f"{EN}[name]": "By sea",
    },
)
create("customer-groups", "customer_group", {"[code]": "friends", "[name]": "Friends"})
create(
    "customers",
    "customer",
    {
        "[firstName]": "Zoé",
        "[lastName]": "O'Neil",
        "[email]": "zoe@example.com",
        "[group]": "friends",
        "[birthday]": "1990-02-28",
        "[phoneNumber]": "+1 555",
        "[subscribedToNewsletter]": "1",
    },
)
create(
    "users",
    "admin_user",
    {
        "[username]": "second",
        "[email]": "second@example.com",
        "[plainPassword]": "Secret-12345",
        "[enabled]": "1",
        "[firstName]": "Ann",
        "[localeCode]": "de_DE",
    },
)
STEPS += [
    # An empty form is already correct: it has the first country of the list.
    ("get", "/admin/countries/new"),
    ("submit", "name=sylius_admin_country ", {"sylius_admin_country[code]": "JP"}),
    ("follow",),
]
create("currencies", "currency", {"[code]": "JPY"})
create("locales", "locale", {"[code]": "nl_NL"})
create("exchange-rates", "exchange_rate", {"[ratio]": "1.2345", "[sourceCurrency]": "USD", "[targetCurrency]": "JPY"})
create("product-association-types", "product_association_type", {"[code]": "set", f"{EN}[name]": "Set"})
create("product-options", "product_option", {"[code]": "length", "[position]": "1", f"{EN}[name]": "Length"})
create(
    "product-attributes",
    "product_attribute",
    {"[code]": "washing", f"{EN}[name]": "Washing", "[configuration][min]": "2", "[configuration][max]": "9"},
    "text/new",
)
create("zones", "zone", {"[code]": "cold", "[name]": "Cold", "[members][0][code]": "JP"}, "country/new")
create(
    "payment-methods",
    "payment_method",
    {"[code]": "invoice", f"{EN}[name]": "Invoice", "[channels][]": ["FASHION_WEB"]},
    "new/offline",
)
create("taxons", "taxon", {"[code]": "coats", f"{EN}[name]": "Coats", f"{EN}[slug]": "coats"}, "new/2")
create(
    "products",
    "product",
    {
        "[code]": "raincoat",
        "[channels][]": ["FASHION_WEB"],
        "[variant][channelPricings][FASHION_WEB][price]": "99.90",
        "[variant][onHand]": "5",
        "[variant][tracked]": "1",
        "[variant][taxCategory]": "books",
        f"{EN}[name]": "Raincoat",
        f"{EN}[slug]": "raincoat",
    },
    "new/simple",
)
create(
    "products",
    "product",
    {"[code]": "boots", "[options]": "dress_size", f"{EN}[name]": "Boots", f"{EN}[slug]": "boots"},
    "new",
)
create("promotions", "promotion", {"[code]": "winter", "[name]": "Winter", "[couponBased]": "1", f"{EN}[label]": "W"})
create("catalog-promotions", "catalog_promotion", {"[code]": "cheap", "[name]": "Cheap", "[channels][]": ["FASHION_WEB"]})
create(
    "channels",
    "channel",
    {
        "[code]": "B2B",
        "[name]": "Partners",
        "[color]": "Gold",
        "[baseCurrency]": "USD",
        "[defaultLocale]": "en_US",
        "[locales][]": ["en_US", "de_DE"],
    },
)
