import re, pathlib
t = pathlib.Path(r"C:\Users\Whishp\Desktop\trofeo-lcd-rs-ru\src\bin\config_editor\ru.rs").read_text(encoding="utf-8")
ent = re.findall(r'\("((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"\)', t)
print("entries:", len(ent))
bad = [(e, r) for e, r in ent if r.count("«") != r.count("»")]
print("unbalanced guillemets:", bad)
bad2 = [(e, r) for e, r in ent if re.search(r"[а-яё][A-Za-z]|[A-Za-z][а-яё]", r)]
print("mixed:", bad2)
bad3 = [(e, r) for e, r in ent if r != r.strip() and not (r.startswith(" ") or r.endswith(" "))]
print("edge spaces:", bad3)