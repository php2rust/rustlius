"""flow.py FLOW...: runs the steps of a flow in both shops and compares each answer.
The PHP shop listens on port 8060 and the port on 8061, each with its own copy of the same
database. The differences go to flow.diff in the folder FLOW_OUT (/tmp/flow).

A flow is a file in compare/flows with a list STEPS of
  ("get", path) | ("follow",) | ("submit", form, {field: value}[, button]) | ("post", path, {field: value}) | ("live", component, {..}) | ("mail", path)
`form` is a text in the form's opening tag. {TOKEN} in a path is the token of the last order address.
("mail", path) opens the newest address in the mails that starts with `path`; it needs mail_sink.py and its folder in MAIL_FOLDER.
"""

import datetime, difflib, email, html, http.client, json, mimetypes, os, pathlib, re, sys
import urllib.parse as U
from html.parser import HTMLParser


class Forms(HTMLParser):
    def __init__(s):
        super().__init__()
        s.forms = []
        s.cur = None
        s.sel = None
        s.area = None

    def handle_starttag(s, t, a):
        a = dict(a)
        if t == "form":
            s.cur = {
                "attrs": a,
                "tag": " ".join(f"{k}={v}" for k, v in a.items()),
                "fields": [],
                "buttons": [],
            }
            s.forms.append(s.cur)
        if not s.cur:
            return
        n = a.get("name")
        f = s.cur["fields"]
        if t == "input" and n and "disabled" not in a:
            ty = a.get("type", "text")
            if ty in ("checkbox", "radio"):
                if "checked" in a:
                    f.append((n, a.get("value", "on")))
            elif ty == "submit":
                s.cur["buttons"].append((n, a.get("value", "")))
            elif ty != "file":
                f.append((n, a.get("value", "")))
        elif t == "button" and n:
            s.cur["buttons"].append((n, a.get("value", "")))
        elif t == "select":
            s.sel = (n, [], "multiple" in a)
        elif t == "option" and s.sel:
            s.sel[1].append((a.get("value", ""), "selected" in a))
        elif t == "textarea":
            s.area = [n, ""]

    def handle_data(s, d):
        if s.area:
            s.area[1] += d

    def handle_endtag(s, t):
        if t == "form":
            s.cur = None
        if t == "select" and s.sel:
            n, o, m = s.sel
            s.sel = None
            c = [v for v, x in o if x] or ([o[0][0]] if o and not m else [])
            if n and s.cur:
                s.cur["fields"] += [(n, v) for v in c]
        if t == "textarea" and s.area:
            if s.cur and s.area[0]:
                s.cur["fields"].append(tuple(s.area))
            s.area = None


INSIDE = {
    "sylius_shop:cart:form": ["sylius_shop:cart:summary"]
}  # the live components in a live component, which the page script sends as its children


def multipart(fields):
    """The body and the header of a form with files."""
    parts = []
    for name, value in fields:
        head = f'Content-Disposition: form-data; name="{name}"'
        if isinstance(value, pathlib.Path):
            kind = mimetypes.guess_type(value.name)[0] or "image/webp"
            head += f'; filename="{value.name}"\r\nContent-Type: {kind}'
            value = value.read_bytes()
        else:
            value = value.encode()
        parts.append(b"--BOUNDARY\r\n" + head.encode() + b"\r\n\r\n" + value + b"\r\n")
    body = b"".join(parts) + b"--BOUNDARY--\r\n"
    return body, {"Content-Type": "multipart/form-data; boundary=BOUNDARY"}


class Shop:
    def __init__(s, name, port):
        s.name = name
        s.port = port
        s.jar = {}
        s.loc = None
        s.body = ""
        s.token = ""
        s.url = "/"
        s.live = {}
        s.kids = {}

    def ask(s, method, path, data=None, headers={}):
        c = http.client.HTTPConnection("127.0.0.1", s.port, timeout=120)
        h = {
            "Host": "127.0.0.1:8060",
            "Accept-Language": "en",
            "User-Agent": "flow",
            "Accept": "text/html",
        } | headers
        if s.jar:
            h["Cookie"] = "; ".join(f"{k}={v}" for k, v in s.jar.items())
        if data is not None:
            h.setdefault("Content-Type", "application/x-www-form-urlencoded")
        h.setdefault("Referer", "http://127.0.0.1:8060" + s.url)
        c.request(method, path, data, h)
        r = c.getresponse()
        s.body = r.read().decode("utf-8", "replace")
        s.status = r.status
        s.headers = r.getheaders()
        s.cookies = []
        for k, v in s.headers:
            if k.lower() == "set-cookie":
                n, _, x = v.partition("=")
                x, _, attrs = x.partition(";")
                s.cookies.append(n + ";" + re.sub(r"expires=[^;]*", "expires", attrs))
                if "Max-Age=0" in attrs or x == "deleted":
                    s.jar.pop(n, None)
                else:
                    s.jar[n] = x
        s.loc = r.getheader("Location")
        s.type = r.getheader("Content-Type")
        if method == "GET" and s.status == 200:
            s.url = path
        for t in re.findall(r'<[a-z]+\s(?:[^<>"]|"[^"]*")*data-live-name-value="[^"]*"(?:[^<>"]|"[^"]*")*>', s.body):
            a = {
                k: html.unescape(v) for k, v in re.findall(r'(data-live-[a-z]+-value)="([^"]*)"', t)
            }
            i = re.search(r' id="([^"]*)"', t)
            if i:
                s.kids[a["data-live-name-value"]] = (
                    i[1],
                    {
                        "fingerprint": a.get("data-live-fingerprint-value", ""),
                        "tag": t[1:].split()[0],
                    },
                )
            if a.get("data-live-props-value"):
                s.live[a["data-live-name-value"]] = (
                    a.get("data-live-url-value") or s.live.get(a["data-live-name-value"], ("",))[0],
                    json.loads(a["data-live-props-value"]),
                )
        for m in re.findall(r"/order/([\w~-]{60,})", (s.loc or "") + s.body):
            s.token = m

    def mailed(s, start):
        """The newest address in the mails that starts with `start` (see mail_sink.py)."""
        mails = pathlib.Path(os.environ["MAIL_FOLDER"]).glob(f"{s.name}.*.eml")
        for path in sorted(mails, key=lambda path: -int(path.name.split(".")[1])):
            mail = email.message_from_bytes(path.read_bytes().partition(b"\n\n")[2])
            text = mail.get_payload(decode=True).decode()
            if found := re.search(r"http://[^/]+(" + re.escape(start) + r"[\w~-]+)", text):
                return found[1]
        return "/no-such-mail"

    def do(s, st):
        k = st[0]
        if k == "get":
            s.ask("GET", st[1].replace("{TOKEN}", s.token))
        elif k == "follow":
            if not s.loc:
                s.status = "no redirect"
                s.cookies = []
                return
            s.ask("GET", re.sub(r"^https?://[^/]+", "", s.loc))
        elif k == "link":
            links = re.findall(r'href="(' + re.escape(st[1]) + r'[^"]*)"', s.body)
            s.ask("GET", html.unescape(links[0]) if links else "/no-such-link")
        elif k == "formaction":
            links = re.findall(r'formaction="(' + re.escape(st[1]) + r'[^"]*)"', s.body)
            path = html.unescape(links[0]) if links else "/no-such-link"
            s.ask("POST", path, U.urlencode(st[2]))
        elif k == "json":
            token = re.search(r'csrf-token-value="([^"]*)"', s.body)
            data = st[3] | {"_csrf_token": html.unescape(token[1]) if token else ""}
            s.ask(st[1], st[2], json.dumps(data), {"Content-Type": "application/json"})
        elif k == "mail":
            s.ask("GET", s.mailed(st[1]))
        elif k == "post":
            s.ask("POST", st[1], U.urlencode(st[2]))
        elif k == "live":
            _, name, updated, action, args = (list(st) + [{}, None, {}][len(st) - 2 :])[:5]
            if name not in s.live:
                s.status = f"no component {name}"
                s.cookies = []
                s.body = ""
                s.loc = None
                return
            url, props = s.live[name]
            d = {
                "props": props,
                "updated": updated,
                "children": dict(v for k, v in s.kids.items() if k in INSIDE.get(name, ())),
            }
            if action:
                d["args"] = args
                url += "/" + action
            s.ask(
                "POST",
                url,
                U.urlencode({"data": json.dumps(d)}),
                {
                    "Accept": "application/vnd.live-component+html",
                    "X-Requested-With": "XMLHttpRequest",
                    "X-Live-Url": s.url,
                },
            )
        elif k == "submit":
            p = Forms()
            p.feed(s.body)
            f = [x for x in p.forms if st[1] in x["tag"]]
            if not f:
                s.status = f"no form {st[1]}"
                s.cookies = []
                s.body = ""
                s.loc = None
                return
            f = f[0]
            v = [(a, b) for a, b in f["fields"] if a not in st[2]]
            for a, b in st[2].items():
                v += [(a, x) for x in (b if isinstance(b, list) else [b]) if x is not None]
            if len(st) > 3:
                v += [b for b in f["buttons"] if b[0] == st[3]] or [(st[3], "")]
            to = U.urljoin("http://h" + s.url, f["attrs"].get("action") or "")
            to = (
                to[len("http://h") :]
                if to.startswith("http://h/")
                else re.sub(r"^https?://[^/]+", "", to)
            )
            m = (f["attrs"].get("method") or "get").upper()
            if any(isinstance(b, pathlib.Path) for _, b in v):
                s.ask(m, to, *multipart(v))
                return
            if m == "GET":
                s.ask("GET", to.split("?")[0] + "?" + U.urlencode(v))
            else:
                s.ask("POST", to, U.urlencode(v))

    def norm(s):
        t = s.body
        t = re.sub(
            r'<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%".*?</svg>',
            "<LOGO>",
            t,
            flags=re.S,
        )
        t = re.sub(
            r'(_(?:csrf_)?token\]?"(?: data-controller="csrf-protection")? value=")[^"]*',
            r"\1TOKEN",
            t,
        )
        t = re.sub(r"(_csrf_token=)[\w.~%-]+", r"\1TOKEN", t)
        t = re.sub(RANDOM, r"\1\2TOKEN", t)
        t = re.sub(r"(csrf-token-value=\")[\w.~-]+", r"\1TOKEN", t)
        # The random number of an accordion of the administration.
        t = re.sub(r"(class=\"accordion\" id=\"|data-bs-parent=\"#)\d+", r"\1NUMBER", t)
        # The minute of an order can change between the two shops.
        t = re.sub(r"(\w+ \d+, \d{4} \d\d):\d\d", r"\1:MINUTE", t)
        t = re.sub(r"[0-9a-f]{2}/[0-9a-f]{2}/[\w-]{20,}(\.\w+)", r"RANDOM\1", t)
        t = re.sub(r"(choices-)[0-9a-f]{8}-[0-9a-f-]{27}", r"\1UUID", t)
        t = re.sub(r"(csrfToken&quot;:&quot;)[^&]*", r"\1TOKEN", t)
        # A time of today can be one second later in the second shop.
        t = re.sub(rf"({datetime.date.today()} \d\d):\d\d:\d\d", r"\1:MINUTE", t)
        t = re.sub(r"(>(?:\d\d-\d\d-\d{4} )?\d\d:\d\d):\d\d(<)", r"\1:SECOND\2", t)
        t = re.sub(r"(_token&quot;:&quot;)[^&]*", r"\1TOKEN", t)
        t = re.sub(r"(checksum&quot;:&quot;)[^&]*", r"\1SUM", t)
        if s.token:
            t = t.replace(s.token, "ORDER")
        t = re.sub(r">\s*<", ">\n<", t)
        l = re.sub(RANDOM, r"\1\2TOKEN", s.loc or "").replace(s.token or "\0", "ORDER")
        return (
            [f"status {s.status}", f"location {l}", f'type {getattr(s,"type",None)}']
            + [
                f"{k.lower()}: {v}"
                for k, v in getattr(s, "headers", [])
                if k.lower().startswith("x-live")
            ]
            + sorted("cookie " + c for c in s.cookies)
            + [re.sub(r"\s+", " ", x).strip() for x in t.split("\n") if x.strip()]
        )


# The random values in the addresses of a payment and of an account
IMAGES = pathlib.Path(os.environ.get("SHOP_ROOT", "/tmp/sylius/core")) / (
    "src/Sylius/Bundle/CoreBundle/Resources/fixtures"
)
RANDOM = r"(payum_token=|/payment/(?:capture|authorize|notify|after-pay)/|/(?:forgotten-password|verify)/)[\w~-]{43,}|(/(?:pay|after-pay)/)[0-9a-f-]{36}"
FLOWS = pathlib.Path(__file__).parent / "flows"
OUT = pathlib.Path(os.environ.get("FLOW_OUT", "/tmp/flow"))
OUT.mkdir(parents=True, exist_ok=True)
out = open(OUT / "flow.diff", "w")
bad = 0
for name in sys.argv[1:]:
    ns = {"IMAGES": IMAGES}
    exec(open(FLOWS / f"{name}.py").read(), ns)
    shops = [Shop("php", 8060), Shop("rust", 8061)]
    for i, st in enumerate(ns["STEPS"]):
        for s in shops:
            s.do(st)
        a, b = [s.norm() for s in shops]
        d = list(difflib.unified_diff(a, b, "php", "rust", lineterm="", n=0))
        print(
            f'{name} {i} {str(st)[:90]} PHP {shops[0].status} RUST {shops[1].status} {("SAME" if isinstance(shops[0].status, int) else "STEP IMPOSSIBLE") if not d else len(d)}'
        )
        for s in shops:
            open(OUT / f"{s.name}.{i}.html", "w").write(s.body)
        if d:
            bad += 1
            out.write(f"=== {name} {i} {st}\n" + "\n".join(d) + "\n")
print("differences:", bad)
