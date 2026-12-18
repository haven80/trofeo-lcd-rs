# trofeo-lcd-rs v3.10.0

Cozy scenes where the readings live in the scenery, a catalogue of scenery for the visual builder, four seasonal screens, and Intel Core temperatures on Linux.

## Added in 3.10.0

- **`layout = cozy-winter`** (also for a portrait screen): a living room with a fireplace, a snowy window and a Christmas tree. The CPU is on the sign over the fire, and the flames grow with the CPU load; the GPU is on the lamp, the memory on the log basket, the weather outside the window and the next days on a board. The clock and the date are on the mantle.
- **`layout = cozy-village`** (also for a portrait screen): a snowy Christmas village at night. CPU, GPU, memory and network on the signs of four houses, the time on the station tower, the weather and the forecast in the corner, smoke from the chimneys and a little train on its track.
- **`layout = cozy-treehouse`** (also for a portrait screen): a tree house in a big tree at dusk. The time on the clock inside, CPU on a hanging sign, GPU on a lantern, memory on a crate, network on a sign, the weather in the sky, a rope ladder and fireflies.
- **`layout = cozy-city`** (also for a portrait screen): a futuristic city at night. Neon billboards with CPU, GPU, memory and network, the time on the tall tower, the weather and forecast in a glass panel, and flying cars.
- **`layout = cozy-stilts`** (also for a portrait screen): a house on stilts over a calm sea at sunset. The time on the wall, CPU, GPU and network on hanging signs, memory on a buoy, the weather in the sky, a pier, a lantern and a boat.
- **`layout = cozy-lodge`** (also for a portrait screen): a log lodge in the mountains under the northern lights. The time on the wall, CPU, GPU, memory and network on a signpost, the weather in the corner, snow, smoke and the aurora.
- **`layout = cozy-deep`** (also for a portrait screen): a glass-dome house on the sea floor. The time inside the dome, CPU and GPU on plates, memory on a treasure chest, network on a yellow submarine, the weather in a panel, with fish and bubbles.
- **The `cozy` element for your own layouts** (`object=fire`, `snow`, `lights`, `smoke`, `fireflies`, `traffic`, `waves`, `aurora`, `bubbles`, `fish` or `train`), also in the visual builder (*Cozy object*).
- **Cozy scenery in the visual builder**: a *Cozy scenery* menu next to the *Add* buttons puts a ready-made `pine`, `tree`, `house`, `mountain`, `cloud`, `lamp` post, `moon` or `sun` on the screen as one element, with its own colours (and the tiers, windows or layers where it makes sense), so a scene can be built from pieces without using up the 200 elements of a layout.
- **Options for the movement, off or on object by object:** `cozy_animation` (master switch), `cozy_fire`, `cozy_lights`, `cozy_snow`, `cozy_smoke`, `cozy_fireflies`, `cozy_traffic`, `cozy_waves`, `cozy_aurora`, `cozy_bubbles`, `cozy_fish`, `cozy_train` (these nine off by default), `cozy_reactive`, `cozy_fps` (2-15, default 8). Also in the editor, under *Screens*.
- **Four seasonal screens**, each with a portrait version, drawn as ordinary free layouts: `winter` (a snowy night with a Christmas tree, fairy lights and gifts), `autumn` (a warm sunset with pumpkins and falling leaves), `spring` (a bright sky, hills and daisies, on a light page) and `summer` (a blue sky, a bright sun and the sea). Each shows the clock, the date, the weather with the next days, and CPU, GPU and memory with their bars. They are still pictures, drawn in about 4 ms, so they cost next to nothing.
- **`perf_log`** (off by default): once a minute, a line in `trofeo-perf.txt` next to the program with where the time went (audio, sensors, drawing, USB write, the FPS events), the screens shown, the frames a second, and the processor and memory of the program, to find out what makes the processor busy; send the file when you report a high CPU use. Off, nothing is measured.
- **Intel Core temperatures on Linux**: the CPU temperature of Intel processors is now read from `coretemp`.

## Light on CPU and memory

- Only a few things move, and each can be switched off. With `cozy_animation = false` the scene is a still picture drawn at the idle rate (2 frames a second).
- The scene takes about 6 ms to draw; the objects are drawn from a few soft shapes, with no pictures loaded.

## Notes

- Nothing changes with the settings you already have.
- The README has a thank-you to everyone who supports the project, a Christmas greeting, and a note that the seasonal themes were an idea of the author's daughter.
- More cozy scenes and more pieces of scenery will come.
