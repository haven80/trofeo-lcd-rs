import re, json, pathlib
ROOT = pathlib.Path(r"C:\Users\Whishp\Desktop\trofeo-lcd-rs-ru")
ru = (ROOT / "src/bin/config_editor/ru.rs").read_text(encoding="utf-8")
keys = set(re.findall(r'\("((?:[^"\\]|\\.)*)",\s*"', ru))
keys = {k.replace('\\"', '"') for k in keys}
import collections
dups = [k for k, c in collections.Counter(k.replace('\\"', '"') for k in re.findall(r'\("((?:[^"\\]|\\.)*)",\s*"', ru)).items() if c > 1]
print("duplicate keys:", dups)
data = json.loads((ROOT / "scripts/strings_en.json").read_text(encoding="utf-8"))
missing = []
seen = set()
def check(s, src):
    if s and s not in seen:
        seen.add(s)
        if s not in keys:
            missing.append((src, s))
for e in data["tr"]:
    check(e["en"], e["file"])
for f in data["fields"]:
    check(f["en"], "schema field")
    if f["help_en"]:
        check(f["help_en"], "schema help")
for e in data["raw"]:
    check(e["en"], e["file"])
# sections and categories
sch = (ROOT / "src/schema.rs").read_text(encoding="utf-8")
sec = sch[sch.index("pub const SECTIONS"):sch.index("pub const THEME_NAMES")]
for m in re.finditer(r'\("([a-z_]+)",\s*"((?:[^"\\]|\\.)*)",\s*"', sec):
    check(m.group(2), "SECTIONS")
cat = sch[sch.index("pub const CATEGORIES"):]
for m in re.finditer(r'\("((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)",\s*&\["', cat):
    check(m.group(1), "CATEGORIES")
# name tables rendered through tr(l, en, it) with variables
for tbl in ("pub const ITEMS", "pub const LAYOUT_NAMES", "pub const TILE_KINDS", "pub const PANEL_KINDS"):
    seg = sch[sch.index(tbl):]
    seg = seg[:seg.index("];")]
    for m in re.finditer(r'\("[a-z0-9_-]+",\s*"((?:[^"\\]|\\.)*)",\s*"', seg):
        check(m.group(1), tbl)
gt = sch[sch.index("pub fn group_title"):]
gt = gt[:gt.index("\n}\n")]
for m in re.finditer(r'=>\s*\("((?:[^"\\]|\\.)*)",\s*"', gt):
    check(m.group(1), "group_title")
print(f"keys in ru.rs: {len(keys)}")
print(f"missing: {len(missing)}")
for src, s in missing:
    print(f"  [{src}] {s}")
