import json, pathlib
ROOT = pathlib.Path(r"C:\Users\Whishp\Desktop\trofeo-lcd-rs-ru")
data = json.loads((ROOT / "scripts/strings_en.json").read_text(encoding="utf-8"))
uniq = []
seen = set()
def add(s):
    if s and s not in seen:
        seen.add(s)
        uniq.append(s)
for e in data["tr"]:
    add(e["en"])
for f in data["fields"]:
    add(f["en"])
    if f["help_en"]:
        add(f["help_en"])
for e in data["raw"]:
    add(e["en"])
out = ROOT / "scripts/strings_unique.txt"
out.write_text("\n".join(uniq), encoding="utf-8")
print(f"{len(uniq)} unique strings -> {out}")