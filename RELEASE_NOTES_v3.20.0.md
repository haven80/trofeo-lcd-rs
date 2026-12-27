# trofeo-lcd-rs v3.20.0

The programs that use the most processor and memory, live, on every dash layout, in your own layouts and in a screen of their own.

## Added in 3.20.0

- **Panels `top_cpu` and `top_ram`**: the programs that use the most processor or memory right now, one row each with a bar under the name. List them like any other panel in `deck`, `cards`, `orbit`, `console`, `blueprint`, `dots`, `lanes` and `pillars` (`cards = cpu | top_cpu | top_ram | gpu`, `orbit = cpu, top_cpu, top_ram`). Where there is room they draw up to five rows; where there is not (the rings of `orbit`, a narrow lane) the first program is the big text and the others are small readings.
- **The `procs` element** for your own layouts and the visual builder (*Top programs*): `procs x=54 y=22 w=42 h=66 sort=ram count=5 color2=#FF6FA8`, with `sort` (`cpu` or `ram`), `count`, `color`, `color2` (the bars), `back` (the track) and `font`.
- **`layout = processes`** (also for a portrait screen): the clock, the date and the two lists side by side.
- **Options** (`top_*`, all live, in the editor under *Deck, Cards, Orbit and Console*): `top_count` (1-10), `top_interval` (seconds between readings), `top_group` (add the processes of the same name up: a browser is one row), `top_exclude` (names left out), `top_cpu_of` (`pc` = % of the whole processor like the Task Manager, `core` = % of one core) and `top_hide_names` (PROGRAM 1, PROGRAM 2... for a screen that is shown on video).
- The settings editor and the visual builder are in Russian too for the new options.

## Light on CPU

- The processes are read by a thread of their own, named `top-procs` (it shows up by name in the `perf_log`), every 2 seconds, and **only while a screen shows one of the lists**: when none does, it reads nothing at all.
- A screen only copies the last result: drawing a list costs a few small texts.

## Notes

- Nothing changes with the settings you already have: the lists appear only if you list them in a layout.
- The idle process is never listed. Memory is the working set on Windows, which can differ a little from the Task Manager's figure.
- The names of the processes can be hidden (`top_hide_names = true`) before showing the screen in a video.
- The version jumps to 3.20.0: the next releases are planned around messages (notifications and more).
