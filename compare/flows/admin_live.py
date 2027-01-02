"""The live parts of the forms: fields that change others, rows that come and go, help actions."""

STEPS = [
    ("get", "/admin/login"),
    ("submit", "login-check", {"_username": "sylius", "_password": "sylius"}),
]


def component(path, name, *steps):
    """Opens a page and sends each (changes, action, arguments) to a live component."""
    STEPS.append(("get", f"/admin/{path}"))
    STEPS.extend(("live", f"sylius_admin:{name}", *step) for step in steps)


def add(name, **kind):
    return ({}, "addCollectionItem", {"name": name, **kind})


def remove(name, index):
    return ({}, "removeCollectionItem", {"name": name, "index": index})


P = "sylius_admin_promotion"
RULES = [
    "cart_quantity",
    "item_total",
    "has_taxon",
    "total_of_items_from_taxon",
    "contains_product",
    "nth_order",
    "shipping_country",
    "customer_group",
]
ACTIONS = [
    "order_fixed_discount",
    "unit_fixed_discount",
    "order_percentage_discount",
    "unit_percentage_discount",
    "shipping_percentage_discount",
]
component(
    "promotions/new",
    "promotion:form",
    ({P + ".code": "live"},),
    ({P + ".code": ""},),
    *[add(f"{P}[rules]", type=rule) for rule in RULES],
    *[add(f"{P}[actions]", type=action) for action in ACTIONS],
    ({P + ".rules.0.configuration.count": "3"},),
    ({P + ".rules.0.type": "nth_order"},),
    remove(f"{P}[rules]", 0),
    remove(f"{P}[actions]", 1),
    add(f"{P}[rules]", type="nth_order"),
)
C = "sylius_admin_catalog_promotion"
component(
    "catalog-promotions/new",
    "catalog_promotion:form",
    ({C + ".scopes.0.type": "for_taxons"},),
    add(f"{C}[scopes]", type="for_taxons"),
    *[({C + ".scopes.0.type": kind},) for kind in ("for_taxons", "for_products", "for_variants")],
    add(f"{C}[actions]", type="percentage_discount"),
    *[({C + ".actions.0.type": kind},) for kind in ("fixed_discount", "percentage_discount")],
    ({C + ".actions.0.configuration.amount": "250"},),
    remove(f"{C}[scopes]", 0),
)
T = "sylius_admin_product"
component(
    "products/new/simple",
    "product:form",
    ({T + ".translations.en_US.name": "Red & blue Häts"}, "generateProductSlug", {"localeCode": "en_US"}),
    ({}, "generateProductSlug", {"localeCode": "de_DE"}),
    add(f"{T}[images]"),
    add(f"{T}[images]"),
    remove(f"{T}[images]", 0),
    ({"attributesToBeAdded": "t_shirt_brand,t_shirt_collection"}, "addAttributes"),
    ({}, "applyToAll", {"attributeCode": "t_shirt_brand", "localeCode": "en_US"}),
    ({}, "removeAttribute", {"attributeCode": "t_shirt_brand"}),
    ({T + ".variant.onHand": "abc", T + ".variant.channelPricings.FASHION_WEB.price": "x"},),
)
component(
    "products/43/edit",
    "product:form",
    ({T + ".code": "changed"},),
    add(f"{T}[images]"),
    ({"attributesToBeAdded": "jeans_brand"}, "addAttributes"),
)
X = "sylius_admin_taxon"
component(
    "taxons/new/2",
    "taxon:form",
    ({X + ".translations.en_US.name": "Winter Çoats"}, "generateTaxonSlug", {"localeCode": "en_US"}),
    ({}, "generateTaxonSlug", {"localeCode": "fr_FR"}),
    add(f"{X}[images]"),
    remove(f"{X}[images]", 0),
)
component(
    "taxons/new",
    "taxon:tree",
    ({}, "moveUp", {"taxonId": 3}),
    ({}, "moveDown", {"taxonId": 2}),
)
component("taxons/new", "taxon:delete", ({}, "delete", {"taxonId": "3"}))
O = "sylius_admin_product_option"
component(
    "product-options/new",
    "product_option:form",
    add(f"{O}[values]"),
    ({O + ".values.0.code": "one", O + ".values.0.translations.en_US.value": "One"},),
    ({}, "applyToAll", {"valueKey": "0", "translationKey": "en_US"}),
    add(f"{O}[values]"),
    remove(f"{O}[values]", 0),
)
component("countries/1/edit", "country:form", add("sylius_admin_country[provinces]"))
component(
    "channels/new",
    "channel:form",
    ({"sylius_admin_channel.baseCurrency": "USD"},),
    ({"sylius_admin_channel.shopBillingData.countryCode": "US"},),
)
component("zones/country/new", "zone:form", add("sylius_admin_zone[members]"), remove("sylius_admin_zone[members]", 0))
component("product-attributes/select/new", "product_attribute:form", add("sylius_admin_product_attribute[configuration][choices]"))
S = "sylius_admin_shipping_method"
component(
    "shipping-methods/new",
    "shipping_method:form",
    *[({S + ".calculator": kind},) for kind in ("flat_rate", "per_unit_rate", "")],
    add(f"{S}[rules]", type="total_weight_less_than_or_equal"),
    *[({S + ".rules.0.type": kind},) for kind in ("total_weight_less_than_or_equal", "order_total_greater_than_or_equal")],
    remove(f"{S}[rules]", 0),
)
component("customers/new", "customer:form", ({"sylius_admin_customer.createUser": "1"},), ({"sylius_admin_customer.email": "no"},))
component("orders/1/edit", "order:form", ({"sylius_admin_order.shippingAddress.countryCode": "CA"},))
component(
    "",
    "dashboard:statistics",
    *[({}, "changeRange", {"period": a, "interval": b}) for a, b in (("year", "month"), ("month", "day"), ("2 weeks", "day"))],
    ({}, "getPreviousPeriod"),
    ({}, "getNextPeriod"),
    ({}, "changeChannel", {"channelCode": "FASHION_WEB"}),
)
component("", "dashboard:new_orders", ({}, "changeChannel", {"channelCode": "FASHION_WEB"}))
component("", "dashboard:channel_selector", ({}, "changeChannel", {"channelCode": "FASHION_WEB"}))
