"""Shows how the routes of the port differ from those of PHP.

python3 compare_routes.py PHP.json PORT.json
"""

import json
import sys

API = ("sylius_api_", "_api_", "api_")


def routes(path):
    with open(path, encoding="utf-8") as file:
        found = json.load(file)
    return {r["name"]: r for r in found if not r["name"].startswith(API)}


php, port = routes(sys.argv[1]), routes(sys.argv[2])
print("not in the port:", [name for name in php if name not in port])
print("only in the port:", [name for name in port if name not in php])
both = [name for name in php if name in port]
print("same order:", both == [name for name in port if name in php])
for name in both:
    for key, value in php[name].items():
        if json.dumps(value) != json.dumps(port[name][key]):
            print(f"{name} {key}: {value} | {port[name][key]}")
