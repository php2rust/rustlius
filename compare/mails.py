"""mails.py FOLDER: compares the mails php.N.eml and rust.N.eml that `mail_sink.py` received. Random values are masked."""

import difflib, email, email.policy, pathlib, re, sys


def norm(path):
    envelope, _, text = path.read_bytes().partition(b"\n\n")
    lines = envelope.decode().splitlines()
    message = email.message_from_bytes(text, policy=email.policy.default)
    for part in message.walk():
        for name, value in part.items():
            if name in ("Date", "Message-ID") or "boundary=" in value:
                value = re.sub(r"[\w.-]{20,}|\d{2}:\d{2}:\d{2}", "X", value)
            lines.append(f"{name}: {value}")
        if not part.is_multipart():
            body = part.get_payload(decode=True).decode(part.get_content_charset() or "utf-8", "replace")
            lines += re.sub(r"(?<=/)[\w~-]{16,}|(?<==)[\w~-]{16,}", "TOKEN", body).splitlines()
    return lines


folder = pathlib.Path(sys.argv[1])
count = {name: len(list(folder.glob(f"{name}.*.eml"))) for name in ("php", "rust")}
print(count)
bad = 0
for index in range(min(count.values())):
    a, b = (norm(folder / f"{name}.{index}.eml") for name in ("php", "rust"))
    d = list(difflib.unified_diff(a, b, "php", "rust", lineterm="", n=0))
    print(index, next((l for l in a if l.startswith("Subject")), "?"), "SAME" if not d else "\n".join(d))
    bad += bool(d)
print("differences:", bad)
