# trofeo-lcd-rs v3.5.0

Four new quiet layouts, the name of your processor and of your graphics card on the screens, and a console that can keep one tile always in focus.

## Added in 3.4.0

- **Four new layouts**, of the same family as `deck`, `cards`, `orbit` and `console`: they show the same panels (`cpu`, `gpu`, `ram`, `net`, `disk`, `clock`, ...), take their colours, theme, font, history and background from the same `dash_*` keys, stack their parts in a column on a portrait panel, and have options of their own in the settings editor (*Deck, Cards, Orbit and Console*).
  - `blueprint`: a technical drawing. Corner marks, a faint dot grid, a ruled header, a thin line graph with a scale and the readings joined to their values by dotted leaders. `blueprint`, `blueprint_frame` (`corners`, `box`, `none`), `blueprint_grid`, `blueprint_ticks`.
  - `dots`: a dot matrix. A big light value over the history drawn as a histogram of dots. `dots`, `dots_rows` (3-16), `dots_shape` (`round`, `square`), `dots_size` (30-100 %).
  - `lanes`: one lane per device, with the value on the left, a graph across the middle and the readings on the right. `lanes`, `lanes_graph` (`area`, `line`, `bars`), `lanes_stats`, `lanes_divider`.
  - `pillars`: a tall capsule per device that fills to its load, with scale marks, the value, a small graph and the readings. `pillars`, `pillars_width` (8-60 %), `pillars_ticks`, `pillars_graph`.

- **Name of the CPU and of the GPU.** Two new switches, `show_cpu_name` and `show_gpu_name` (settings editor, *What to show*), add the model to the CPU and GPU label: `CPU Ryzen 7 9800X3D`, `GPU RTX 5070 Ti`. The program finds the names by itself (the graphics card with the most memory of its own, so not the one inside the processor) and reads them once, in the background. They are shown on the CPU and GPU tiles of `tiles`, on `deck`, `cards`, `orbit` and `console`, and on the widgets of the classic layouts. Off by default.
- **Three styles.** `device_name_style`: `short` (default: `Ryzen 7 9800X3D`, `RTX 5070 Ti`), `full` (`AMD Ryzen 7 9800X3D`, `NVIDIA GeForce RTX 5070 Ti`) or `model` (`9800X3D`, `RTX 5070 Ti`, for the narrow places, where a long name is cut).
- **Your own text.** `cpu_name` and `gpu_name` (settings editor, *System*) replace the name that was found; they are not shared with a design.
- **In your own layouts.** The texts `{cpu_name}` and `{gpu_name}` give the name (whatever the two switches say), also in the layout builder's list.

- **A fixed focus in `console`.** `console_focus` can now be the name of a tile (`cpu`, `gpu`, `ram`, `net`, `disk`, `clock`, `pihole`, `drives`, ...): that tile is always the one in focus (the first of its kind in the row; no focus if it is not there), besides `rotate`, `load` and `none`. In the settings editor, *Deck, Cards, Orbit and Console*.

## Fixed

- The drop-down lists of the settings editor, the list of screens above all, now have a height of about half the window and scroll inside it, so they never run off a small window.

## Notes

- Nothing changes unless you turn the switches on.
- The built-in free designs (`halo`, `gauges`, ...) and the classic info block keep their fixed labels; the name is in the texts `{cpu_name}` and `{gpu_name}` for the layouts you write yourself.
