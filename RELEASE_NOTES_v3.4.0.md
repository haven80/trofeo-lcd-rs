# trofeo-lcd-rs v3.4.0

The screens can now show the name of your processor and of your graphics card.

## Added in 3.4.0

- **Name of the CPU and of the GPU.** Two new switches, `show_cpu_name` and `show_gpu_name` (settings editor, *What to show*), add the model to the CPU and GPU label: `CPU Ryzen 7 9800X3D`, `GPU RTX 5070 Ti`. The program finds the names by itself (the graphics card with the most memory of its own, so not the one inside the processor) and reads them once, in the background. They are shown on the CPU and GPU tiles of `tiles`, on `deck`, `cards`, `orbit` and `console`, and on the widgets of the classic layouts. Off by default.
- **Three styles.** `device_name_style`: `short` (default: `Ryzen 7 9800X3D`, `RTX 5070 Ti`), `full` (`AMD Ryzen 7 9800X3D`, `NVIDIA GeForce RTX 5070 Ti`) or `model` (`9800X3D`, `RTX 5070 Ti`, for the narrow places, where a long name is cut).
- **Your own text.** `cpu_name` and `gpu_name` (settings editor, *System*) replace the name that was found; they are not shared with a design.
- **In your own layouts.** The texts `{cpu_name}` and `{gpu_name}` give the name (whatever the two switches say), also in the layout builder's list.

## Fixed

- The drop-down lists of the settings editor, the list of screens above all, now have a height of about half the window and scroll inside it, so they never run off a small window.

## Notes

- Nothing changes unless you turn the switches on.
- The built-in free designs (`halo`, `gauges`, ...) and the classic info block keep their fixed labels; the name is in the texts `{cpu_name}` and `{gpu_name}` for the layouts you write yourself.
