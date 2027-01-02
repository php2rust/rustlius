"""Each form of an entity, sent without a change; then the page that follows."""

FORMS = {
    "users/1": "sylius_admin_admin_user",
    "catalog-promotions/1": "sylius_admin_catalog_promotion",
    "channels/1": "sylius_admin_channel",
    "countries/1": "sylius_admin_country",
    "customers/1": "sylius_admin_customer",
    "customer-groups/1": "sylius_admin_customer_group",
    "orders/1": "sylius_admin_order",
    "payment-methods/1": "sylius_admin_payment_method",
    "products/1": "sylius_admin_product",
    "products/43": "sylius_admin_product",
    "product-association-types/1": "sylius_admin_product_association_type",
    "product-attributes/1": "sylius_admin_product_attribute",
    "product-options/1": "sylius_admin_product_option",
    "product-reviews/1": "sylius_admin_product_review",
    "products/43/variants/163": "sylius_admin_product_variant",
    "promotions/1": "sylius_admin_promotion",
    "promotions/2": "sylius_admin_promotion",
    "promotions/1/coupons/1": "sylius_admin_promotion_coupon",
    "shipping-methods/1": "sylius_admin_shipping_method",
    "taxons/2": "sylius_admin_taxon",
    "tax-categories/1": "sylius_admin_tax_category",
    "tax-rates/1": "sylius_admin_tax_rate",
    "zones/1": "sylius_admin_zone",
}
STEPS = [
    ("get", "/admin/login"),
    ("submit", "login-check", {"_username": "sylius", "_password": "sylius"}),
]
for path, form in FORMS.items():
    STEPS += [("get", f"/admin/{path}/edit"), ("submit", f"name={form}", {}), ("follow",)]
