import re, pathlib
ROOT = pathlib.Path(r"C:\Users\Whishp\Desktop\trofeo-lcd-rs-ru")
text = (ROOT / "src/bin/config_editor/ru.rs").read_text(encoding="utf-8")
# entries: ("EN", "RU")
entries = re.findall(r'\("((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"\)', text)
print(f"entries: {len(entries)}")
# allowed latin tokens inside Russian values
allowed = re.compile(r'^(Trofeo|Vision|USB|TRCC|TOP|LEFT|RAM|FPS|GPU|CPU|RAM|Pi-hole|hole|Steam|Epic|GOG|Xbox|AMD|Ryzen|NVIDIA|GeForce|RTX|ffmpeg|exe|Ctrl|V|S|Alt|D|Delete|Alt|HH|MM|MB|KB|MB/s|RPM|W|dB|°|C|s|ms|px|RGB565|JPEG|PNG|WebP|BMP|GIF|jpg|png|bmp|gif|mp4|json|txt|jpg|name|background|theme|custom|all|cover|main|light|dark|landscape|portrait|center|deck|cards|orbit|console|blueprint|dots|lanes|pillars|matrix|rain|aquarium|sea|ink|network|globe|amber|violet|crimson|snow|lagoon|deep|tropical|ice|arena|zen|cockpit|tactical|neon|synthwave|telemetry|quest|arcade|classic|vinyl|poster|minimal|radial|equalizer|wave|cassette|vu|mosaic|polaroid|slide|blur|global|recent|session|total|resolution|memory|store|design|default|temp|load|none|off|auto|both|lines|list|short|full|model|cross|black|12h|PM|AM|NOW|PLAYING|EN|IT|RU|lcd_index|trofeo_lcd|trofeo_config|trofeo_config|trofeo-screen|trofeo-perf|LibreHardwareMonitor|Options|Remote|Web|Server|Run|Settings|Web|interface|API|Configure|app|password|PresentMon|fps_diag|lhm_list|pactl|list|short|sources|PulseAudio|PipeWire|microphone|line|in|Windows|Linux|GitHub|gallery|GitHub|account|page|box|send|MM-DD|12-24|08-15|http|192|168|admin|23|00|07|00|4|5|60|100|15|3|2|1|0|4096|16384|5x7|Poppins|320x240|1920x462|0416|5302|6\.86|11\.3|9\.16|170|270|690|DIGITAL|CH|2026|2024|23:00|07:00|14:05|2:05|144|1240|780|65|70|50|85|400|2\.17|2\.6\.0|2\.5\.1|v|beta|nightly|9800X3D|5070|Ti|730|AppState|appid|name|Counter|\\\u0022)$')
problems = []
for en, ru in entries:
    # find latin letters adjacent to cyrillic (mixed script inside a word)
    for m in re.finditer(r'[A-Za-z][А-Яа-я]|[А-Яа-я][A-Za-z]', ru):
        problems.append((en, ru, f"mixed: ...{ru[max(0,m.start()-12):m.end()+12]}..."))
    # doubled spaces inside Russian text
    if "  " in ru and not ru.startswith(" ") and not ru.endswith(" "):
        problems.append((en, ru, "double space"))
    # latin o/a/e typed inside cyrillic word (common miskeys): look for cyrillic word containing single latin letter surrounded by cyrillic
    for m in re.finditer(r'[А-Яа-я][A-Za-z][А-Яа-я]', ru):
        problems.append((en, ru, f"latin letter inside cyrillic word: {m.group(0)}"))
for p in problems:
    print(p)
print(f"problems: {len(problems)}")