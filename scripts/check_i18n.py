import re, pathlib
t = pathlib.Path(r"C:\Users\Whishp\Desktop\trofeo-lcd-rs-ru\src\i18n.rs").read_text(encoding="utf-8")
bad = [m.group(0) for m in re.finditer(r"[А-Яа-я][A-Za-z]|[A-Za-z][А-Яа-я]", t)]
print("mixed:", bad[:20])
dbl = [m.group(0) for m in re.finditer(r'"[А-Яа-яA-Za-z ]*  [А-Яа-яA-Za-z ]*"', t)]
print("double:", dbl[:10])