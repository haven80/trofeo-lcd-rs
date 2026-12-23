import re, pathlib
ROOT = pathlib.Path(r"C:\Users\Whishp\Desktop\trofeo-lcd-rs-ru")
STR = r'"((?:[^"\\]|\\.)*)"'
tr_re = re.compile(r'\btr\(\s*[^,()]+,\s*' + STR, re.S)
for name in ("src/bin/config_editor.rs", "src/bin/config_editor/builder.rs"):
    text = (ROOT / name).read_text(encoding="utf-8")
    matched = {m.start() for m in tr_re.finditer(text)}
    for m in re.finditer(r'\btr\(', text):
        if m.start() not in matched:
            line = text[: m.start()].count("\n") + 1
            snippet = text[m.start() : m.start() + 130].replace("\n", " ")
            print(f"{name}:{line}: {snippet}")