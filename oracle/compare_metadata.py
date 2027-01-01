#!/usr/bin/env python3
"""compare_metadata.py RECORDED MADE: the values of the metadata that differ."""
import json, sys

def walk(path, a, b):
    if isinstance(a, dict) and isinstance(b, dict):
        for key in list(a) + [k for k in b if k not in a]:
            yield from walk(path + [key], a.get(key, "(missing)"), b.get(key, "(missing)"))
        if a and list(a) != list(b) and set(a) == set(b):
            yield path + ["(order)"], list(a), list(b)
    elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)):
            yield from walk(path + [str(i)], x, y)
    elif a != b:
        yield path, a, b

recorded, made = (json.load(open(file)) for file in sys.argv[1:3])
count = 0
for path, a, b in walk([], recorded, made):
    count += 1
    print(" / ".join(path), "\n   PHP ", json.dumps(a)[:300], "\n   Rust", json.dumps(b)[:300])
same = sum(list(recorded[k].items()) == list(made.get(k, {}).items()) and not any(walk([], recorded[k], made[k])) for k in recorded)
print(f"{count} differences; {same} of {len(recorded)} entities the same")
