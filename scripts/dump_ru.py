import re, pathlib
ROOT = pathlib.Path(r"C:\Users\Whishp\Desktop\trofeo-lcd-rs-ru")
t = (ROOT / "src/bin/config_editor/ru.rs").read_text(encoding="utf-8")
ent = re.findall(r'\("((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"\)', t)
out = [f"{e} => {r}" for e, r in ent]
(ROOT / "scripts/ru_values.txt").write_text("\n".join(out), encoding="utf-8")
i = (ROOT / "src/i18n.rs").read_text(encoding="utf-8")
scr = re.findall(r'Lang::Ru => "((?:[^"\\]|\\.)*)"', i)
(ROOT / "scripts/ru_screen.txt").write_text("\n".join(scr), encoding="utf-8")
print(len(out), len(scr))