"""Positions, coupons, variants, pictures and the search fields of the forms."""

STEPS = [
    ("get", "/admin/login"),
    ("submit", "login-check", {"_username": "sylius", "_password": "sylius"}),
    # Coupons: a wrong and a correct instruction, then one coupon.
    ("get", "/admin/promotions/1/coupons/generate"),
]
G = "sylius_admin_promotion_coupon_generator_instruction"
C = "sylius_admin_promotion_coupon"
V = "sylius_admin_product_generate_variants"
W = "sylius_admin_product_variant"
AUTO = "/admin/ajax/autocomplete/sylius_admin_"
STEPS += [
    ("submit", f"name={G} ", {G + "[amount]": "0", G + "[codeLength]": "99"}),
    ("submit", f"name={G} ", {G + "[amount]": "3", G + "[codeLength]": "1", G + "[usageLimit]": "0"}),
    ("get", "/admin/promotions/1/coupons/new"),
    ("submit", f"name={C} ", {}),
    (
        "submit",
        f"name={C} ",
        {C + "[code]": "THANKS", C + "[usageLimit]": "5", C + "[expiresAt]": "2030-01-31"},
    ),
    ("follow",),
    ("get", "/admin/promotions/1/coupons/"),
    ("submit", "action=/admin/promotions/1/coupons/1 ", {}),
    ("follow",),
    # Variants
    ("get", "/admin/products/76/variants/generate"),
    ("submit", f"name={V} ", {}),
    ("follow",),
    ("get", "/admin/products/76/variants/?limit=100"),
    ("submit", "action=/admin/products/76/variants/bulk-delete ", {"ids[]": [479, 480]}),
    ("follow",),
    ("get", "/admin/products/76/variants/new"),
    ("submit", f"name={W} ", {}),
    ("submit", f"name={W} ", {W + "[code]": "one-more", W + "[optionValues][jeans_size]": "jeans_size_m", W + "[channelPricings][FASHION_WEB][price]": "12"}),
    ("follow",),
    # The search fields
    ("get", AUTO + "product?query="),
    ("get", AUTO + "product?query=jeans"),
    ("get", AUTO + "product?query=jeans&page=2"),
    ("get", AUTO + "taxon?query=men"),
    ("get", AUTO + "taxon?query=%3Cb"),
    ("get", AUTO + "product_variant?query=dress"),
    ("get", AUTO + "product_attribute?query=brand"),
    ("get", AUTO + "nothing?query=brand"),
    # Wrong addresses
    ("get", "/admin/products/9999/edit"),
    ("get", "/admin/nothing"),
    ("get", "/admin/products/?criteria%5Bsearch%5D%5Bvalue%5D=%25&sorting%5Bcode%5D=desc&page=99"),
    ("get", "/admin/products/taxon/3?limit=50"),
]
# Pictures
U = "sylius_admin_admin_user"
T = "sylius_admin_product"
X = "sylius_admin_taxon"
PICTURE = IMAGES / "adminAvatars" / "john.webp"  # noqa: F821, flow.py gives IMAGES
STEPS += [
    ("get", "/admin/users/1/edit"),
    ("submit", f"name={U} ", {U + "[avatar][file]": IMAGES.parent / "config/app/config.yml"}),  # noqa: F821
    ("submit", f"name={U} ", {U + "[avatar][file]": PICTURE}),
    ("follow",),
    ("get", "/admin/users/1/edit"),
    ("formaction", "/admin/users/1/remove-avatar", {"_method": "PUT"}),
    ("follow",),
    ("get", "/admin/products/1/edit"),
    ("submit", f"name={T} ", {T + "[images][7][position]": "0", T + "[images][7][type]": "main", T + "[images][7][file]": PICTURE}),
    ("follow",),
    ("get", "/admin/taxons/2/edit"),
    ("submit", f"name={X} ", {X + "[images][0][type]": "banner", X + "[images][0][file]": PICTURE}),
    ("follow",),
]
VARIANTS = "/admin/ajax/product-variants/update"
TAXONS = "/admin/ajax/product-taxons/update?taxonId=2"
STEPS += [
    ("get", "/admin/products/43/variants/?limit=100"),
    ("json", "PUT", VARIANTS, {"productVariants": [{"id": 163, "position": 3}, {"id": 166, "position": "0"}]}),
    ("get", "/admin/products/43/variants/?limit=100"),
    ("json", "PUT", VARIANTS, {"productVariants": [{"id": 163, "position": "last"}]}),
    ("json", "PUT", VARIANTS, {"productVariants": []}),
    ("get", "/admin/taxons/2/products/?limit=100"),
    ("json", "PUT", TAXONS, {"productTaxons": [{"id": 1, "position": 5}, {"id": 15, "position": "1"}]}),
    ("get", "/admin/taxons/2/products/?limit=100"),
    ("json", "PUT", TAXONS, {"productTaxons": [{"id": 1, "position": "x"}]}),
    ("get", "/admin/taxons/2/products/?limit=100"),
]
STEPS += [
    ("submit", "action=/admin/taxons/2/products/bulk-delete ", {"ids[]": [3, 5]}),
    ("follow",),
    ("get", AUTO + "taxon?query=men&extra_options=broken"),
]
