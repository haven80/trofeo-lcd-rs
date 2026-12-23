#!/usr/bin/env python3
"""Extract every English UI string from the config editor and the schema, for translation."""
import re, json, sys, pathlib

ROOT = pathlib.Path(r"C:\Users\Whishp\Desktop\trofeo-lcd-rs-ru")
ce = (ROOT / "src/bin/config_editor.rs").read_text(encoding="utf-8")
bd = (ROOT / "src/bin/config_editor/builder.rs").read_text(encoding="utf-8")
sc = (ROOT / "src/schema.rs").read_text(encoding="utf-8")

STR = r'"((?:[^"\\]|\\.)*)"'

def unesc(s):
    s = s.replace('\\"', '"').replace('\\\\', '\\').replace('\\n', '\n')
    return re.sub(r'\\u\{([0-9a-fA-F]+)\}', lambda m: chr(int(m.group(1), 16)), s)

# 1) tr(l, "EN", "IT") calls — first string arg after the language variable.
tr_re = re.compile(r'\btr\(\s*[^,()]+,\s*' + STR, re.S)
tr_strings = []
for name, text in (("config_editor.rs", ce), ("builder.rs", bd)):
    for m in tr_re.finditer(text):
        tr_strings.append((name, unesc(m.group(1))))

# 2) Field::new(key, section, EN, IT) + chained .help(EN, IT) in schema.rs.
field_re = re.compile(r'Field::new\(\s*' + STR + r'\s*,\s*' + STR + r'\s*,\s*' + STR + r'\s*,\s*' + STR, re.S)
help_re = re.compile(r'\.help\(\s*' + STR + r'\s*,\s*' + STR, re.S)
fields = []
pos = 0
events = []
for m in field_re.finditer(sc):
    events.append((m.start(), "field", m))
for m in help_re.finditer(sc):
    events.append((m.start(), "help", m))
events.sort(key=lambda e: e[0])
cur = None
for _, kind, m in events:
    if kind == "field":
        cur = {"key": unesc(m.group(1)), "section": unesc(m.group(2)), "en": unesc(m.group(3)), "it": unesc(m.group(4)), "help_en": None, "help_it": None}
        fields.append(cur)
    else:
        if cur is not None and cur["help_en"] is None:
            cur["help_en"] = unesc(m.group(1))
            cur["help_it"] = unesc(m.group(2))

# 3) Raw UI literals not wrapped in tr(): heading/label/button take the string first;
# selectable_label/radio/checkbox take (value, "text").
raw_re = re.compile(r'(?:ui\.heading|ui\.label|ui\.button|egui::Button::new|egui::RichText::new)\(\s*' + STR, re.S)
raw_re2 = re.compile(r'(?:ui\.selectable_label|ui\.radio|ui\.checkbox|ui\.radio_value)\(\s*[^,]+,\s*' + STR, re.S)
raws = []
for name, text in (("config_editor.rs", ce), ("builder.rs", bd)):
    for rx in (raw_re, raw_re2):
        for m in rx.finditer(text):
            s = unesc(m.group(1))
            if s and not s.startswith("tr("):
                raws.append((name, s))

out = {
    "tr": [{"file": f, "en": s} for f, s in tr_strings],
    "fields": fields,
    "raw": [{"file": f, "en": s} for f, s in raws],
}
dest = ROOT / "scripts/strings_en.json"
dest.write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
uniq_tr = sorted({s for _, s in tr_strings})
uniq_raw = sorted({s for _, s in raws})
print(f"tr calls: {len(tr_strings)} (unique {len(uniq_tr)})")
print(f"fields: {len(fields)} (with help: {sum(1 for f in fields if f['help_en'])})")
print(f"raw literals: {len(raws)} (unique {len(uniq_raw)})")
print("WROTE", dest)