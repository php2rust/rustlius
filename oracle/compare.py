"""Compares the containers of the extensions: Rust with PHP.

Usage: compare.py DATA OUT [ALIAS [LINES]]: a table, or the differences of one extension.
"""
import difflib, glob, os, re, sys

data, out = sys.argv[1:3]
alias = sys.argv[3] if len(sys.argv) > 3 else None
limit = int(sys.argv[4]) if len(sys.argv) > 4 else 80


def blocks(path):
    """The parameters, and the services and aliases by id."""
    text = open(path).read()
    # The recorded site is the repository of the shop, not a project that installs it.
    text = text.replace("ROOT/vendor/sylius/sylius/src/", "ROOT/src/")
    params = re.search(r"<parameters>(.*?)</parameters>\n  (?=<services>)", text, re.S)
    found = {}
    for b in re.finditer(r"^    <(service|defaults)\b.*?(?:/>\n|\n    </service>\n)", text, re.S | re.M):
        block = b.group(0)
        first = block.split("\n", 1)[0]
        if not first.rstrip().endswith("/>"):
            pass
        else:
            block = first + "\n"
        found[re.search(r'id="([^"]*)"', first).group(1) if 'id="' in first else first] = block
    return (params.group(1) if params else "").splitlines(), inline(found)


# A service without a name of a YAML file.
ANONYMOUS = re.compile(r"\.\d+_\w+~[\w.]+")


def inline(services):
    """PHP files and YAML files write two things in another way, which mean the same:
    a service without a name, and an argument that is null without its service."""
    for id, block in services.items():
        services[id] = "\n".join(l.strip() for l in block.splitlines()).replace('on-invalid="null"', 'on-invalid="ignore"')
    nameless = {id: re.sub(r' id="[^"]*"', "", block, count=1) for id, block in services.items() if ANONYMOUS.fullmatch(id)}

    def definition(match):
        block = nameless.get(match.group(2))
        if block is None:
            return match.group(0)
        return f"<{match.group(1)}>\n{expand(block)}\n</argument>"

    def expand(block):
        return re.sub(r'<(argument(?: key="[^"]*")? type="service") id="(\.\d+_[^"]*)"/>', definition, block)

    return {id: expand(block) for id, block in services.items() if id not in nameless}


total = same_total = 0
for php in sorted(glob.glob(f"{data}/extensions/*.xml")) + [f"{data}/merged.xml", f"{data}/compiled.xml"]:
    name = re.sub(r"^\d+-", "", os.path.basename(php))[:-4]
    if alias and name != alias:
        continue
    rust = f"{out}/{name}.xml"
    if not os.path.exists(rust):
        if not alias:
            print(f"{name:45} not made")
        continue
    (pp, ps), (rp, rs) = blocks(php), blocks(rust)
    same = sum(1 for k, v in ps.items() if rs.get(k) == v)
    total += len(ps)
    same_total += same
    extra = [k for k in rs if k not in ps]
    order = [k for k in ps if k in rs] == [k for k in rs if k in ps]
    params = sum(1 for l in difflib.unified_diff(pp, rp, lineterm="", n=0) if l[0] in "+-" and l[:3] not in ("+++", "---"))
    if not alias:
        print(f"{name:45} services {same:5}/{len(ps):5}  extra {len(extra):4}  order {'ok' if order else 'NO'}  parameter lines {params}")
        continue
    lines = list(difflib.unified_diff(pp, rp, "php parameters", "rust parameters", lineterm="", n=0))
    for k, v in ps.items():
        if k not in rs:
            lines.append(f"missing: {k}")
        elif rs[k] != v:
            lines += list(difflib.unified_diff(v.splitlines(), rs[k].splitlines(), f"php {k}", f"rust {k}", lineterm="", n=0))
    lines += [f"extra: {k}" for k in extra]
    if not order:
        both = [[k for k in a if k in b] for a, b in ((ps, rs), (rs, ps))]
        moved = list(difflib.unified_diff(*both, "php order", "rust order", lineterm="", n=1))
        lines += moved
    print("\n".join(l[:400] for l in lines[:limit]))
if not alias:
    print(f"total {same_total}/{total}")
