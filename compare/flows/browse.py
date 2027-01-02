T = "/en_US/taxons/category/t-shirts"
STEPS = [
    ("get", T + q)
    for q in [
        "",
        "?limit=18",
        "?page=2",
        "?page=3",
        "?page=9",
        "?sorting%5Bprice%5D=asc",
        "?sorting%5Bprice%5D=desc&page=2",
        "?sorting%5Bname%5D=desc",
        "?sorting%5Bname%5D=asc",
        "?sorting%5BcreatedAt%5D=asc",
        "?sorting%5Bnope%5D=asc",
        "?limit=999",
        "?criteria%5Bsearch%5D%5Bvalue%5D=echo",
        "?criteria%5Bsearch%5D%5Bvalue%5D=nothing%20here",
        "?criteria%5Bsearch%5D%5Bvalue%5D=%25&sorting%5Bprice%5D=asc",
    ]
]
STEPS += [
    ("get", "/en_US/taxons/" + t)
    for t in [
        "caps/simple",
        "caps/with-pompons",
        "category/dresses",
        "jeans/men",
        "jeans/women",
        "nope/nope",
    ]
]
for l in ["de_DE", "fr_FR", "pl_PL", "zh_CN", "es_ES"]:
    STEPS += [
        ("get", f"/{l}/"),
        ("get", f"/{l}/login"),
        ("get", f"/{l}/cart/"),
        ("get", f"/{l}/register"),
    ]
STEPS += [
    ("get", "/xx_XX/"),
    ("get", "/en_US/products/radiant-rays-cap"),
    ("get", "/en_US/switch-locale/de_DE"),
    ("follow",),
    ("get", "/en_US/switch-currency/EUR"),
    ("follow",),
    ("get", "/en_US/products/apollo-t-shirt/reviews/"),
]
