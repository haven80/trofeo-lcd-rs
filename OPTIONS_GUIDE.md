# Options guide

Every setting trofeo_lcd supports, in one place, with examples. For a shorter,
inline-commented version you can copy and edit directly, see
[`trofeo.conf.example`](./trofeo.conf.example).

## Settings editor (`trofeo_config`)

If you prefer clicking to typing, `trofeo_config` (`trofeo_config.exe` on Windows) edits
the same file for you.

- **Where to put it**: in the same folder as `trofeo_lcd.exe` (and `trofeo.conf`). It
  opens `trofeo.conf` from its own folder; to edit another file, start it with the path
  as its first argument, or use *Open...* in the window.
- **The preview** at the top is drawn by `trofeo_lcd` itself (it needs
  `trofeo_lcd.exe` next to the editor), with sample data (clock, CPU/GPU values, a song,
  ...), so backgrounds, effects, layouts, tiles, colors and fonts look exactly as on the
  display. Choose *Nothing playing* / *Music playing (spectrum)* / *Music card* to see the other
  states, *Animate* to see the movement, and the layout selector to see each screen
  of a rotation.
- **Search.** The box at the top of the list finds a setting by its label (English or Italian), its key (`clock_format`) or its hint: every word you type must match. The results come from all the sections, grouped under the name of their section, and can be changed right there; *go to the section* opens the section they belong to. The X next to the box clears the search.
- **Settings I changed** (under the search box) lists only the settings that are written in the file, from all sections, each with its `x` to put it back to the default.
- **Categories.** The sections are gathered by theme: *Screen and sensors*, *Look*, *Screens*, *Music and games*, *Online*, *System* and *Share*. The group that holds the section you are in is open; the others are closed until you click them. The list scrolls and its width can be dragged, so every section can be reached on a small display; the **Preview** box in the top bar hides the picture of the screen to leave all the room to the settings, and the window is fitted to the display when it opens.
- **Restart notice.** After saving, if one of the settings you changed needs a restart of `trofeo_lcd`, a notice at the bottom lists them; press OK to dismiss it. The others apply by themselves within a second.
- **Import a design.** On the *Share your design* page, paste the settings of a design from the gallery and press *Import*: only the look is taken (see [Share your design](#share-your-design)), the values that are not valid and the settings that are not part of the look are listed and left out, and nothing is saved until you press Save.
- **Sections** on the left cover everything in this guide. An asterisk marks the settings
  that need a restart of `trofeo_lcd`; a number shows how many settings of that section
  you changed. A setting you leave at its default is not written to the file; the small
  `x` next to a setting removes it from the file again. *Raw file* shows the text of the
  file, for anything the form does not cover.
- **Saving** keeps your comments and every line the editor does not touch, writes the
  changes it makes under a "Added by the settings editor" comment (or in place, when the
  key is already in the file), and copies the old file to `trofeo.conf.bak` the first time you save in each session.
  A running `trofeo_lcd` applies the saved changes within a second (hot reload).
- If the preview shows a red message, that is the real program refusing a value, in its
  own words; nothing is saved until you press *Save*.
- The editor is not resident: close it when you are done, `trofeo_lcd` does not need it.
  On Linux the file dialogs are replaced by a text box with the path.
- **Language of the window**: English or Italian, switch at the top right. The choice is
  remembered in `trofeo_config.ini` (next to the editor, or in your user settings folder if that one
  cannot be written). Until you choose, it starts in Italian when `language = it` is in the file you
  are editing, or when the system language is Italian (Linux), and in English otherwise.
  `--lang en` / `--lang it` on the command line wins over everything.
- **If it says "requires elevation (os error 740)"**: `trofeo_lcd.exe` is set to always run as
  administrator (Properties, Compatibility). The editor asks Windows to start it for the preview without
  elevation, and if Windows refuses, open `trofeo_config.exe` as administrator too. The autostart task starts
  `trofeo_lcd.exe` elevated by itself: you do not need to set that flag.

## How settings work

- **Config file**: copy `trofeo.conf.example` to `trofeo.conf`, next to the
  executable (or in the folder you launch it from), or point to any file with
  `--config <FILE>`. `trofeo.config` also works, if you prefer that name.
- **Priority**: built-in defaults < `trofeo.conf` < command-line arguments.
  A command-line flag always wins over the config file.
- **Every `key = value` line has a matching CLI flag**: replace `_` with `-`
  and add `--` in front (`text_color = red` ↔ `--text-color red`). This guide
  gives the config-file form; assume the CLI form exists unless noted. The
  reverse isn't always true: a handful of flags (screenshot hotkey, OpenRGB
  sync, `hide_console`, the FPS/silence tuning flags, `deepcool_update_ms`)
  are command-line-only — each is marked below.
- **Live reload**: `trofeo.conf` is re-read once a second. Save the file and
  changes apply immediately — no restart needed — *except* for the handful of
  options listed in [Requires a restart](#requires-a-restart). If a saved file
  has an error, the previous (working) settings stay active, and the reason is
  written to `trofeo-errors.txt` next to the executable (useful with
  `hide_console = true`, where you can't see the console).
- **Comments and quoting**: `#` starts a comment, except when it begins a hex
  color: at the start of a value (`cpu_color = #FFC800`) or right after a comma
  in a list (`spectrum_gradient = #FF0080, #00FFFF`). Values can be
  quoted (`orientation = "portrait"`) or not — quotes are optional and
  stripped either way.
- **Booleans** accept `true`/`false`, `1`/`0`, `yes`/`no`, `on`/`off`.

### Minimal example

```ini
# trofeo.conf
orientation = landscape
language = en
text_color = #FFFFFF
clock_color = #00C8FF
brightness = 90
```

That alone is a valid file — every option not mentioned just keeps its
default.

## Requires a restart

Of the options that actually live in `trofeo.conf`, everything reloads live
*except* `deepcool`, `fps_monitor`, `weather_city`, `ticker_source`,
`ticker_refresh_min`, `start_in_tray`, `lcd_index`, `start_other_screens` and the three `update_*` keys — change one of these in the file and the program tells
you on the next reload that a restart is needed, while the rest of the file
still applies live.

Separately, a handful of options only exist as command-line flags at all
(`--openrgb-device`, `--openrgb-poll-ms`, `--hide-console`, `-k`/
`--screenshot-key`, `--idle-fps`, `--active-fps`, `--deepcool-update-ms`) —
since they're never read from `trofeo.conf`, the only way to change them is
to relaunch the program with different arguments. Each is marked
"command-line only" below. `--silence-threshold`/`--silence-timeout-ms` used
to be command-line only too, but are now also `trofeo.conf` keys
(`silence_threshold`, `silence_timeout_ms`) that apply live, like everything
else in the file — the CLI flags still work and take priority if both are set.

## Trofeo Vision 6.86 and the `0416:5302` family

The **Trofeo Vision 6.86** (1280×480) is confirmed working. The protocol is taken from the
thermalright-trcc-linux project. The screen is recognised by itself and its size comes from the handshake.
The other screens of the family are not verified: other sizes with JPEG pictures (the size comes from the model
byte; for a model that is not in the program's table the console says so and `panel_size` is used) and the small
320×240 screens with RGB565 pictures.

| Key | Flag | Values | Default |
|---|---|---|---|
| `hid_mount` | `--hid-mount` | `auto` \| `0` \| `90` \| `180` \| `270` (degrees the picture is turned for the way the panel is mounted) | `auto` |
| `hid_header` | `--hid-header` | `raster` (the size of the picture sent) \| `panel` (the panel's own size); JPEG screens | `raster` |
| `hid_resend_ms` | `--hid-resend-ms` | `0`-`1000` (milliseconds; `0` = off): keep sending the last picture every this many ms, from a thread of its own | `0` |
| `hid_rgb565` | `--hid-rgb565` | `auto` \| `little` \| `big`: byte order of the pixels of the small RGB565 screens (`auto` = by model) | `auto` |
| — | `--lcd-test` | numbered test pictures, 5 s each; then it asks for the number of the upright one and writes the values into `trofeo.conf` | |

**The screen test.** In the settings editor (Screen section) press *Start the screen test*: the screen shows
numbered pictures (8 for JPEG screens: every `hid_mount` with each `hid_header`; 4 for the RGB565 ones: mount 90 or
270 with each byte order) and you click the number of the upright one (readable text, `TOP LEFT` in the top left
corner, the arrow pointing right); the values are filled in, then press Save. Without the editor run
`trofeo_lcd --lcd-test` and type the number. The values apply live. `orientation` and `flip` work on top of them,
as on the other screens. Close the vendor program (TRCC) first: only one program can drive the screen.

**If the whole screen blinks, dims or goes blank.** Some units seem to blank the picture when no data reaches them for a moment (reported on a 6.86 with model byte SUB = 1: at 2–15 fps everything disappears, at 120 fps the picture only dims). `hid_resend_ms` makes a thread of its own keep sending the last picture every this many milliseconds, **also while the next picture is being drawn and encoded**, so the panel never waits for data. The new picture goes out as soon as it is ready, between two repeats. `1` was the best value on the screen it was tried on (higher values made the flicker worse); it costs USB traffic and a little CPU, since the picture is a few tens of KB each time. It applies live. `0` (default) is off.

`auto` mount is `90` for a 6.86 whose model byte SUB is 2 and for the RGB565 screens, `0` otherwise. RGB565 screens need
a 240×320 raster, so only 90 and 270 give a picture. Not supported: screens that do not answer the handshake (some
Frozen Warframe SE units restart on it) and the 320×320 RGB565 model.

## Orientation, flip, margins

| Key | CLI | Values | Default |
|---|---|---|---|
| `orientation` | `--orientation` | `landscape`, `portrait` | `landscape` |
| `flip` | `--flip` | `true`/`false` | `false` |
| `margin` | `--margin <PX>` | integer px, all sides | `0` |
| `margin_top`/`margin_bottom`/`margin_left`/`margin_right` | `--margin-top` etc. | integer px, one side (overrides `margin` for that side) | `0` |

`portrait` draws the UI on a 462×1920 canvas (the panel mounted upright) instead
of the native 1920×462. `flip` adds a further 180° on top of either orientation
— use it if the image comes out upside down.

```ini
orientation = portrait
flip = true          # upright, but rotated 180° (upside down mount)
margin_top = 30       # push everything down 30px (e.g. to clear a bezel)
```

## Language

| Key | CLI | Values | Default |
|---|---|---|---|
| `language` | `--language` | `en`, `it`, `de`, `es`, `fr`, `pt`, `ua`, `ru` | `en` |

Only the on-screen text (weekday/month names, labels like "NOW PLAYING",
weather conditions) follows this. Console/log output is always in English.
The weather city-search (geocoding) also prefers place names in the chosen
language. Since the bitmap font has no accented letters, each translation is
written accent-free: German spells out umlauts (`AE`/`OE`/`UE`) and `ß` as
`SS`; Italian, Spanish, French and Portuguese simply drop the accent (Italian
keeps its existing apostrophe-for-accent day names, e.g. `Lunedi'`).
Ukrainian (`ua`, or its ISO code `uk`) and Russian (`ru`) are written in Cyrillic, which both fonts draw.

```ini
language = it
# language = de   # German
# language = es   # Spanish
# language = fr   # French
# language = pt   # Portuguese
# language = ua   # Ukrainian
# language = ru   # Russian
```

## Background

| Key | CLI | Values | Default |
|---|---|---|---|
| `background` | `--background <FILE>` | path to an image (jpg/png/bmp), animated GIF, or video | none |
| `background_color` | `--background-color` | a solid color: a name (`black`, `white`, `green`, `pink`, …), `#RRGGBB` or `R,G,B` | none (dark navy) |
| `background_dim` | `--background-dim` | `0`-`100` | `40` |
| `ffmpeg` | `--ffmpeg <PATH>` | path to `ffmpeg.exe` | next to the exe, then `PATH` |
| `background_fit` | `--background-fit` | `cover`, `stretch`, `contain`, `original` | `cover` |
| `background_position` | `--background-position` | a [position](#positions) | `center` |
| `background_offset_x`/`background_offset_y` | `--background-offset-x/-y` | integer px (+ = right/down) | `0` |

**Solid color.** `background_color` fills the whole panel with one flat color
(behind the margins, the panels and everything else). Names are not case sensitive,
spaces / `-` / `_` are ignored (`dark green` = `darkgreen`) and Italian and Indonesian
names work too. Available names: `black`, `white`, `gray`, `lightgray`, `darkgray`,
`silver`, `red`, `darkred`, `green`, `darkgreen`, `lightgreen`, `lime`, `olive`, `blue`,
`navy`, `lightblue`, `skyblue`, `yellow`, `gold`, `cyan`, `teal`, `turquoise`, `magenta`,
`pink` (pale pink), `hotpink`, `salmon`, `coral`, `orange`, `brown`, `beige`, `purple`,
`violet`, `indigo`, `lavender`. For anything else use hex: `#1B2A4A`. An image, GIF or
video (`background`) or an animated effect, if you also set one, is shown instead.
The same names and hex codes work for every color option (`text_color`, `clock_color`,
`tiles_bg_color`, …).

Video backgrounds need ffmpeg; `background_dim` darkens the image so text
stays readable over it. With an animated background (GIF or video) the idle
FPS is automatically raised to the active FPS, so the animation stays smooth
even while nothing else is happening. For a soft moving background that needs
no file at all see [Animated background effect](#animated-background-effect-plasma-aurora-lava-waves-matrix-rain-aquarium-sea-ink-veil-network-globe).

```ini
background = C:\Pictures\space.mp4
background_dim = 55
background_fit = cover
ffmpeg = C:\ffmpeg\bin\ffmpeg.exe

# or a flat color instead of a picture:
# background_color = black        # a name ...
# background_color = #0B1D3A      # ... or a hex code
```

## Animated background effect (plasma, aurora, lava, waves, matrix, rain, aquarium, sea, ink, veil, network, globe)

Instead of a picture, the background can be a slow, soft effect whose colors
blend into each other and drift: a plasma, curtains of aurora, a lava lamp or
silk-like waves — a minimal **digital rain** (`matrix`, `rain`) an **aquarium** seen from the side, a **sea** at sunset, clouds of **ink** in water, silky bands of light (**veil**), a **network** of nodes and lines or a turning **globe**. It is drawn behind everything (clock, status lines, spectrum,
the pixel game, layouts), costs almost no CPU, and you choose the colors, the
speed and the brightness.

| Key | CLI | Values | Default |
|---|---|---|---|
| `background_effect` | `--background-effect` | `plasma` / `aurora` / `lava` / `waves` / `matrix` / `rain` / `aquarium` / `sea` / `ink` / `veil` / `network` / `globe` / `none` | `none` |
| `effect_palette` | `--effect-palette` | `pastel` / `fluo` / `neon` / `candy` / `sunset` / `ocean` / `aurora` / `fire` / `forest` / `ice` / `mono` / `rainbow` / `custom`; for `matrix` / `rain` also `matrix` (green) / `amber` / `violet` / `crimson` / `snow` (white); for `aquarium` and `sea` also `lagoon` / `deep` / `tropical`; `ink` uses `sunset` unless you choose; `veil` uses `midnight` unless you choose (night palettes: `midnight` / `dusk` / `ember` / `mint` / `rose` / `slate`, they work in every other place that takes a palette too); `network` and `globe` use `ice` unless you choose; several (comma-separated) or `all` rotate | `neon` |
| `effect_colors` | `--effect-colors` | 2 or more colors, e.g. `#FF0080, #00FFFF` | — |
| `effect_palette_interval` | `--effect-palette-interval` | `5`-`3600` seconds (rotation period) | `60` |
| `effect_speed` | `--effect-speed` | `0` (frozen) - `100` (fast) | `30` |
| `effect_scale` | `--effect-scale` | `25`-`400` % (size of the features; bigger = larger, calmer shapes) | `100` |
| `effect_brightness` | `--effect-brightness` | `0`-`100` | `40` |
| `effect_fps` | `--effect-fps` | `1`-`30` | `8` |
| `effect_theme` | `--effect-theme` | `dark` / `light` (`matrix`, `rain`, `aquarium`, `sea`, `ink`, `network` and `globe`: a white background instead of a dark one; the other styles ignore it) | `dark` |
| `effect_flip` | `--effect-flip` | `true` / `false` (`aquarium` only: upside down, the water hangs from the top of the panel, the light rays and the bubbles go the other way; `effect_level` is then measured from the top) | `false` |
| `effect_level_source` | `--effect-level-source` | `none` / `cpu` / `gpu` / `ram` (`aquarium` and `sea`: the water level follows that load, smoothly, never below 5 %; `effect_level` is then not used; if the reading is missing the level of `effect_level` is used) | `none` |
| `effect_reactive` | `--effect-reactive` | `true` / `false` (`aquarium`, `sea`, `ink`, `veil`: the music moves them: taller waves and brighter light with the bass, more and faster ink, wider bands; the frame rate rises to at least 15, a load-driven level to at least 10) | `false` |
| `effect_level` | `--effect-level` | `0`-`100` % (`aquarium` and `sea`: how high the water reaches, `0` empty, `100` full; `veil`: how many specks float about, `0` none; `network` and `globe`: how many nodes, `0` few, `100` many) | `50` |

- **Styles** (`background_effect`): `plasma` is the classic demoscene look (a
  sum of waves and a moving ring); `aurora` is undulating bands of light; `lava`
  is soft blobs that drift and merge; `waves` is smooth diagonal ripples (silk).
  `matrix` is a minimal digital rain: columns of characters (digits and letters)
  falling at different speeds, each with a bright head and a fading tail, on a dark
  background. `rain` is the same idea reduced to the bare minimum: thin streaks of
  light with no characters. Both are sparse (well under a quarter of the panel is lit),
  so text stays readable, and they cost less than the soft styles. `effect_scale`
  sets the size of the characters / thickness of the streaks, `effect_speed` how fast
  they fall (`30` is a calm rain).
- **Sea** (`background_effect = sea`): a sky (a sunset in the dark variant, a clear day in the
  light one) with the **sun** on the horizon, and five **layers of waves**, each larger and
  darker than the one behind: the far ones take the orange of the sky, the near ones the color of
  the water (`lagoon`, `deep`, `tropical`...), all with a light edge; the two nearest have
  **foam**, and the sun leaves a column of **glitter** on the water that widens towards you.
  `effect_level` is how much of the panel is sea (`50` = the horizon in the middle),
  `effect_scale` the size of the waves, `effect_speed` their speed. It works in portrait too.
- **Ink** (`background_effect = ink`): clouds of coloured ink spreading and curling in dark
  water (dark ink on white paper in the light variant), made of a warped fractal noise. The
  colors come from the palette (`sunset` unless you choose, `neon`, `ocean`, `fire`,
  `rainbow` look good) and drift along it; `effect_scale` is the size of the swirls.
- **Veil** (`background_effect = veil`): five slow bands of light swaying over a deep night
  gradient, drawn on a coarse grid and smoothed (with a light dither so the dark gradient has
  no steps), and a few specks drifting upwards. The colours are the palette's depth table:
  `midnight` (default), `dusk`, `ember`, `mint`, `rose` and `slate` are made for it.
  `effect_level` is the number of specks, `effect_scale` the width of the bands, `effect_speed`
  their speed. About 4 ms a frame on a large screen.
- **Water as a gauge and with the music** (aquarium, sea, ink): `effect_level_source` makes the
  water level follow the load of the CPU, the GPU or the RAM (a full tank = a busy PC), and
  `effect_reactive = true` lets the music move the picture: taller surface waves and brighter
  rays in the aquarium, higher near waves and a glowing sun in the sea, thicker and faster ink.
  The sea and the ink cost about 15 ms a frame on a large screen (the aquarium 4 ms): lower
  `effect_fps` to make them lighter.
- **Aquarium** (`background_effect = aquarium`): the panel becomes the glass of an
  aquarium seen from the side. A moving, slightly irregular **water surface** with a
  bright edge separates the dark air from the water, so you always see where the water
  ends; under it the water darkens with depth, soft **rays of light** slant down from the
  surface, a fine net of **caustics** shimmers near the top and a few **bubbles** rise and
  fade as they reach the surface. `effect_level` decides how much of the panel is water
  (`50` = half; `80` = nearly full with the surface in the top fifth; `0` = empty). The
  surface works in portrait as well. With `effect_flip = true` the whole tank is upside down: the water hangs
  from the top of the panel and `effect_level` is measured from the top. `effect_speed` is the speed of the waves and bubbles,
  `effect_scale` makes waves, bubbles and light patterns larger (and calmer).
  Colors: `lagoon` (turquoise, the default), `deep` (blue to navy), `tropical`
  (green-turquoise); any other palette works too — its lightest color is the surface and
  its darkest the bottom, whatever order the colors are written in (so `ocean`, `ice` or your own
  `effect_colors = #FFD28A, #7A2E00` give water of those colors). If you do not set
  `effect_brightness`, the aquarium uses `65` instead of `40` (water needs more light to look
  like water). Cost: about 5 ms per frame, a bit more than the soft styles; lower
  `effect_fps` to 5 if you want it lighter.
- **Network** (`background_effect = network`): points drifting slowly on small orbits, joined by
  thin lines while they are near each other, so the net keeps changing shape; the lines fade as they
  stretch. A few nodes have a ring around them. There is no text, only lines and dots.
  `effect_level` is the number of nodes (`50` is about one every 120 pixels), `effect_scale` the
  spacing and size of everything (bigger = fewer, larger nodes), `effect_speed` how fast they drift.
- **Globe** (`background_effect = globe`): the same idea on a sphere that turns slowly and tilts a
  little, with the near side clearer than the far one and a faint outline. It sits in the middle of
  the panel; `effect_scale` makes it larger (above 100 it grows beyond the top and bottom edges)
  or smaller, `effect_level` the number of nodes.
- **Colors of network and globe**: lines take a grey tinted by the colors of the nodes they join,
  and the nodes are drawn in the palette's colors. The default is `ice` (blue-grey, like a
  blueprint); a one-colour palette such as `crimson` gives grey lines with red nodes, and a
  several-colour one (`neon`, `rainbow`) gives nodes of different colors. If you set no
  `effect_brightness` they use `70`. Cost: about 1.5 ms (network) and 3 ms (globe) per frame.
- **Light (white) variants** (`effect_theme = light`): `matrix` and `rain` become dark
  characters / streaks on a white page (the tails fade into the white; a faint tint of the
  palette is added to it), and the `aquarium` becomes a white room with pale water that gets
  deeper in color towards the bottom, a dark edge on the surface so it still stands out, white
  rays and caustics. The same palettes are used (`matrix` green, `amber`, `violet`, `crimson`,
  `lagoon`, `deep`, `tropical`, …), and `effect_brightness` now sets how saturated they are
  (higher = stronger colors; `65` by default in the light variants, `40` for the dark
  `matrix` / `rain`). Remember to give the text on top a dark color (`clock_color`, `text_color`).

  ```ini
  background_effect = aquarium
  effect_theme = light
  effect_palette = lagoon
  clock_color = #14323C
  text_color = #14323C
  ```
- **Rain colors**: if you set no palette, `matrix` and `rain` are green. One-colour
  presets made for them: `matrix` (green, also `green` / `verde`), `amber` (old
  terminal), `violet`, `crimson` and `snow` (white). Any other palette works too
  (`neon` gives multi-colour streaks), as do your own `effect_colors` (two or more). These five presets are not part of `all`.
- **Colors** (`effect_palette`): `pastel` soft light tones, `fluo` highlighter
  colors (hot pink, yellow, green, cyan, violet), `neon` magenta / violet / blue /
  cyan, `candy` sweet pinks and mints, `sunset`, `ocean`, `aurora` (greens and
  violet), `fire`, `forest`, `ice`, `mono` (silvery grey) and `rainbow` (the whole
  hue circle). Several names rotate with a smooth cross-fade every
  `effect_palette_interval` seconds, and `all` goes through every preset.
- **Your own colors**: `effect_colors = #FF0080, #00FFFF, #FFD000` (two or more,
  `#RRGGBB` or color names) makes a looping palette of its own. On its own it is
  used directly; write `custom` in the `effect_palette` list to rotate it with the
  presets (`effect_palette = pastel, custom`).
- **Speed**: `30` is a slow drift (a full change takes about a minute); `0` freezes
  the picture; `100` is lively. A calm speed looks smooth even at a few frames per second.
- **Brightness** (`effect_brightness`, 0-100): how strong the colors are. Lower it
  to keep text readable — dark palettes (`ocean`, `aurora`, `fire`, `sunset`,
  `neon`) read well at 35-55. Light palettes such as `pastel` and `candy` look
  best brighter (70-85) with a dark text color instead:

  ```ini
  background_effect = plasma
  effect_palette = pastel
  effect_brightness = 80
  clock_color = #28243C
  text_color = #28243C
  ```
- It replaces `background` (an image or video you also set is not used while an
  effect is on); `background_dim` does not apply, `effect_brightness` does the
  same job. It works with `margin`, `panel_opacity` and `text_backdrop` (panels
  and backdrops blend over it) and in portrait orientation.
- **Music screen**: `music_bg = effect` paints the same effect behind the album
  cover (style, palette, speed and size from the keys above, plasma if no style
  is set), with `music_bg_brightness` as its brightness. The cover and the text stay
  on top. `music_bg = none` instead lets the global effect show through.

**CPU cost.** The picture is only calculated at about 6 000 points (one every 12
pixels) and stretched to the whole panel through a color table, so building a
frame takes around a millisecond. The rest of the work — JPEG-encoding and sending
the frame — is the same as for any other frame; it is the **number of frames** that
matters, which is why the effect has its own `effect_fps` (8 by default,
`1`-`30`). While an effect is moving, the idle screen runs at that rate instead of
2 fps; with the pixel game on it runs at the active FPS anyway. To be as light as
possible, lower `effect_fps` (4-5 is still smooth at the default speed) or set
`effect_speed = 0`, which freezes the picture and keeps the idle screen at its
normal 2 fps. A fast `effect_speed` needs a higher `effect_fps` to look smooth.

```ini
# minimal digital rain, amber like an old terminal
background_effect = matrix
effect_palette = amber

# a network of nodes and lines (or: globe), on white, grey lines with red nodes
# background_effect = network
# effect_theme = light
# effect_palette = crimson
# clock_color = #202833
# text_color = #202833

# an aquarium, water up to 60% of the height
# background_effect = aquarium
# effect_palette = lagoon
# effect_level = 60
# effect_flip = true            # aquarium upside down
# effect_level_source = cpu     # aquarium / sea: the water level follows the CPU load
# effect_reactive = true        # aquarium / sea / ink: the music moves them

background_effect = aurora
effect_palette = ocean, aurora, neon     # rotates, cross-fading
effect_palette_interval = 90
effect_speed = 25
effect_brightness = 45
effect_fps = 6
```

## What to show — `show` / `hide`

| Key | CLI | Values | Default |
|---|---|---|---|
| `show` | `--show <LIST>` | comma-separated element names — show **only** these | everything on |
| `hide` | `--hide <LIST>` | comma-separated element names — turn these **off** | nothing hidden |

Element names: `cpu, gpu, uptime, time, date, mem` (or `ram`)`, net, disk,
volume, nowplaying, weather, spectrum, ticker, clock, clock_date, dashboard`.

**The FPS in the standard screens.** For people who do not want a separate gaming screen (`gaming_screen = false`): `fps_item = true`
(or `fps` in a `show` list) adds an item "FPS 144" to the info block of the standard screens (`default`, `default2`). It appears only
while a game gives FPS (see [In-game FPS dashboard](#in-game-fps-dashboard-restart-required)) and disappears afterwards. It is
an item like the others: in the one-line style it follows the GPU, in the list style it has its own line, and in per-item mode
(`default2`) it has its own `fps_size`, `fps_position`, `fps_color` and `fps_backdrop`. With it on, the FPS no longer also appears
inside the GPU line. The tiles already have an `fps` tile, and `deck`, `cards`, `orbit` and `console` have an `fps` panel (list it in `deck = ...`, `orbit = ...` and so on): big FPS number, graph, frame time and GPU load, "no game" when nothing is running.

![FPS item, one-line style](img/standard-fps-lines.png)

![FPS item, per-item mode: big, green, top right](img/standard-fps-items.png)

Detail fields inside the CPU/GPU lines can also be individually hidden:
`cpu_freq, cpu_temp, cpu_power, gpu_temp, gpu_hotspot, gpu_power, gpu_fan, gpu_clock, gpu_fps`, and the fan speeds
of [LibreHardwareMonitor](#fans-and-sensors-librehardwaremonitor) in the CPU line: `cpu_fan, case_fan, pump`. `gpu_hotspot` (the GPU hot spot temperature) is the one detail that is off
by default: turn it on with `show = gpu_hotspot`.

`show` and `hide` can combine: `show` first restricts to a subset, `hide` then
removes from what's left.

```ini
# Only these four, nothing else:
show = cpu, mem, clock, nowplaying

# Everything except these two:
hide = disk, volume

# Keep the big clock visible during playback (normally the spectrum takes over):
hide = spectrum

# Hide GPU fan speed and clock from the CPU/GPU detail line:
hide = gpu_fan, gpu_clock
```

## Colors

| Key | CLI | Applies to |
|---|---|---|
| `color` | `--color` | EQ spectrum bars |
| `text_color` | `--text-color` | info block + dashboard text |
| `clock_color` | `--clock-color` | the big clock |

Accepted formats: `default` (spectrum only — green→yellow→red gradient),
a hex code `#RRGGBB`, `R,G,B` (0-255 each), or a name: `red, green, blue,
yellow, cyan, magenta, white, orange, purple`.

```ini
color = default          # gradient spectrum
text_color = #E0E0E0
clock_color = orange
```

## Font

| Key | CLI | Values | Default |
|---|---|---|---|
| `font` | `--font` | `pixel` (the blocky 5x7 font) / `smooth` (anti-aliased Poppins) | `pixel` |
| `font_weight` | `--font-weight` | `auto` / `light` / `regular` / `medium` (only for `smooth`) | `auto` |

`font = smooth` changes the font of **every** text of the program: the status lines, the big
clock and the date, all the preset layouts, the music screen, the ticker, the weather panel and
the game's coin counter. Capital letters keep the same height as in the pixel font, so each
screen keeps its proportions, but the text is mixed case ("Thursday, 15 October 2026"), has
accents and the degree sign, and its edges are smooth also over a picture or an animated
background. Both fonts show Cyrillic (Ukrainian, Russian, ...), e.g. in song titles: the pixel
font in capitals, the smooth one with the letters of Montserrat. `font_weight = auto` uses a stronger weight (medium) for small text and a lighter
one for big text such as the clock; the other values force one weight everywhere. With
`smooth`, the lines of the status block are a little farther apart, to leave room for letters
such as g, p and y.

The `tiles` layout is not affected: it has its own `tiles_font` (`smooth` or `pixel`, smooth by
default). The characters of the `matrix` background and the pixel game's drawings are always
pixel art.

```ini
font = smooth
# font_weight = medium
```

## Spectrum styles and colors

The EQ spectrum (shown while music plays) can be drawn in several styles and
with several color palettes. All keys apply live (no restart) and are also CLI
flags (`--spectrum-style led`, ...). With none of them set, the spectrum looks
exactly as it always did. To put a spectrum in your own screen (as a row, a column or a circle, left or right channel, bass or highs) see [The spectrum in a layout](#the-spectrum-in-a-layout); the gain, the compressor and the audio device are there too.

| Key | CLI | Values | Default |
|---|---|---|---|
| `spectrum_style` | `--spectrum-style` | `bars`, `led`, `peaks`, `area`, `mirror`, a comma list, or `all` | `bars` |
| `spectrum_style_interval` | `--spectrum-style-interval` | `2`-`3600` seconds | `30` |
| `spectrum_palette` | `--spectrum-palette` | `default`, `rainbow`, `fire`, `ocean`, `sunset`, `neon`, `ice`, `matrix`, `purple`, `custom`, a comma list, or `all` | unset (uses `color`) |
| `spectrum_palette_interval` | `--spectrum-palette-interval` | `2`-`3600` seconds | `20` |
| `spectrum_gradient` | `--spectrum-gradient` | 2 or more colors, comma-separated | none |
| `spectrum_rainbow_speed` | `--spectrum-rainbow-speed` | `0`-`360` degrees/second | `30` |

**Styles**

- `bars` — the classic solid bars.
- `led` — bars made of separate LED-like segments, with dim "ghost" segments
  above the lit ones (hi-fi VU look).
- `peaks` — solid bars plus a small cap that holds at the loudest recent
  level, then falls slowly.
- `area` — a smooth filled wave with a bright outline.
- `mirror` — bars growing up *and* down from a centre line.

One style stays fixed. Several (`spectrum_style = led, area, mirror`) or `all`
rotate every `spectrum_style_interval` seconds.

**Palettes**

- `default` — the original green → yellow → red gradient by level.
- `rainbow` — hue by position across the bars, scrolling over time
  (`spectrum_rainbow_speed`; `0` keeps it still).
- `fire`, `ocean`, `sunset`, `neon`, `ice`, `matrix`, `purple` — ready-made
  gradients from quiet (bottom/low) to loud (top/high).
- `custom` — your own gradient from `spectrum_gradient`. Colors are hex
  (`#FF0080`) or names (`red, orange, ...`), at least 2, spread evenly from
  quiet to loud. Setting `spectrum_gradient` without `spectrum_palette` uses
  it directly.

One palette stays fixed. Several (`spectrum_palette = fire, ocean, neon`) or
`all` (every preset, including the rainbow) rotate every
`spectrum_palette_interval` seconds, with a 2-second cross-fade between them.
A palette overrides `color` (and the OpenRGB color) for the spectrum only;
`color` still applies to everything else it did before.

```ini
spectrum_style = led
spectrum_palette = neon

# Rotate everything: a new look every 30s, new colors every 20s
spectrum_style = all
spectrum_palette = all

# Your own colors, hot pink to cyan
spectrum_gradient = #FF0080, #00FFFF

# Slow rainbow, mirrored
spectrum_style = mirror
spectrum_palette = rainbow
spectrum_rainbow_speed = 10
```

## Music screen (now-playing card)

| Key | CLI | Values | Default |
|---|---|---|---|
| `music_screen` | `--music-screen` | `true`/`false` | `false` |
| `music_layout` | `--music-layout` | `classic` / `vinyl` / `poster` / `minimal` / `radial` / `equalizer` / `wave` / `cassette` / `vu` | `classic` |
| `music_clock` | `--music-clock` | `true`/`false` (new designs) | `true` |
| `music_album` | `--music-album` | `true`/`false` (new designs) | `true` |
| `music_glow` | `--music-glow` | `0`-`100` (new designs) | `50` |
| `music_colors` | `--music-colors` | one or more colors (new designs) | from the cover |
| `music_font` | `--music-font` | `auto` / `smooth` / `pixel` | `auto` |
| `music_text_color` | `--music-text-color` | color | white |
| `music_bg` | `--music-bg` | `gradient` / `blur` / `color` / `solid` / `none` / `effect` | `gradient` |
| `music_bg_brightness` | `--music-bg-brightness` | `0`-`100` | `40` |
| `music_bg_blur` | `--music-bg-blur` | `0`-`100` (only `blur`) | `70` |
| `music_bg_fit` | `--music-bg-fit` | `center` / `stretch` (only `blur`) | `center` |
| `music_bg_color` | `--music-bg-color` | color (only `solid`) | `#121218` |
| `music_progress` | `--music-progress` | `true`/`false` | `true` |
| `music_spectrum_color` | `--music-spectrum-color` | `cover` / `main` / a color / several colors / preset names / `all` | `cover` |
| `music_stats` | `--music-stats` | list of `cpu`, `gpu`, `ram`, `net`, `disk`, `time`, `uptime`; or `all` / `none` | `cpu, gpu, ram` |

With `music_screen = true`, while a track is playing the whole panel becomes a
Spotify-style card: the **album cover** on the left (rounded, with a soft glow),
**artist, title and album** next to it, a **progress bar with times**, and the
**spectrum on the side**. The background follows the cover (see below) and
the accent color (artist line, progress bar, spectrum) is taken
from the cover, so every album gets its own look. Titles too long to fit scroll.
In portrait orientation the cover goes on top, the text below it and the
spectrum at the bottom. When the music stops the normal screen/layout comes back.

- **Designs** (`music_layout`, *applies live*). Besides the classic card there are eight more
  designs, picked in the settings editor (Music section) or with `music_layout = ...`. All of them show
  the cover, title, artist, album, the progress bar with the times (`music_progress`), the spectrum, the
  small system line at the bottom (`music_stats`) and the clock (`music_clock`), on the background chosen
  with `music_bg` (the gradient or the blurred cover work very well). The colours come from the cover;
  `music_colors` replaces them (the equalizer, the vu and the cassette have colours of their own). The
  spectrum is drawn by each design in its own way, so `spectrum_style` and `music_spectrum_color` are for
  the classic card only. In portrait orientation the designs stack: picture, text, spectrum.

**`vinyl`** — a record that spins (the cover is its label) with a tonearm that moves along the track.

![vinyl](img/music-vinyl.png)

**`poster`** — the cover big and the title in huge letters, with a mirrored spectrum.

![poster](img/music-poster.png)

**`minimal`** — only the title, centred, with a faint wave behind it and a thin progress line.

![minimal](img/music-minimal.png)

**`radial`** — the spectrum as rays around the cover, the progress as a circle.

![radial](img/music-radial.png)

**`equalizer`** — a hi-fi equaliser of LED blocks (green, yellow, red) with the peaks held.

![equalizer](img/music-equalizer.png)

**`wave`** — soft layered waves under the cover and the title.

![wave](img/music-wave.png)

**`cassette`** — a tape: the reels turn and swap their tape as the track goes on.

![cassette](img/music-cassette.png)

**`vu`** — two analogue VU meters and a small display, like an amplifier.

![vu](img/music-vu.png)

- The card replaces the status lines and the ticker while it is shown (it is a
  full screen of its own). The in-game dashboard still wins while you are gaming.
- **Spectrum color** (`music_spectrum_color`), separate from the main screen's
  `spectrum_palette`:
  - `cover` (default) — tinted with the cover's accent color, so every album looks different.
  - a **fixed color**, `music_spectrum_color = #1DB954` (or a name such as `cyan`) — flat, the same for every track.
  - **two or more colors**, `music_spectrum_color = #FF0080, #00FFFF` — a gradient, quiet to loud.
  - **preset names**, `music_spectrum_color = fire` or `fire, ocean, neon` (or `all`) — the same
    presets as `spectrum_palette`; several rotate every `spectrum_palette_interval` seconds.
  - `main` — use the main screen's `spectrum_palette` / `spectrum_gradient` (the cover color
    if those are not set). This is how version 1.0.33 and earlier behaved.

  Presets and colors cannot be mixed in one list. `purple` is a preset; for the plain
  color write `#800080`. The spectrum *style* (`spectrum_style`) is still shared with the main screen.
- **Background** (`music_bg`):
  - `gradient` (default) — the cover's dominant color, brightest next to the
    cover and fading to near-black toward the spectrum (the Spotify look).
  - `blur` — the cover itself, blurred. `music_bg_blur` sets how much (0 = barely,
    100 = a soft color wash). `music_bg_fit = center` takes a centred slice of the
    cover with the panel's proportions; `stretch` squeezes the whole cover to the
    panel (the look of versions up to 1.0.31).
  - `color` — one flat color, the cover's dominant one.
  - `solid` — one flat color of your choice, `music_bg_color` (`#RRGGBB`, `R,G,B`
    or a name), the same for every track.
  - `none` — keep whatever is behind (solid color, your `background` image or the
    [background effect](#animated-background-effect-plasma-aurora-lava-waves-matrix-rain-aquarium-sea-ink-veil-network-globe));
    the cover and text are drawn on top.
  - `effect` — the animated background effect (plasma, aurora, lava, waves, matrix, rain, aquarium, network or globe, with
    the style, palette, speed and size you set in its section; plasma if you set none),
    drawn just for this screen. `music_bg_brightness` is its brightness.

  `music_bg_brightness` (0-100) is how strong the cover color is in `gradient`,
  `blur` and `color` (lower = darker, more contrast for the text; it does not
  affect `solid`). The glow around the cover is kept in every mode except `none` and `effect`.
  The old `music_blur = false` still works (it means `music_bg = none`) when
  `music_bg` is not set. Without a cover, `blur` falls back to the gradient.
- **Footer** (`music_stats`): a small line of system info in the strip at the very
  bottom, e.g. `CPU 23% 54C   GPU 61% 48C   MEM 12000/32000MB`. Pick what you want and
  the order: `music_stats = cpu, gpu, ram, net`; `all` shows everything (also `disk`,
  `time` and `uptime`); `none` turns it off. Temperatures appear when the sensors
  provide them, units follow `net_unit` / `mem_unit`, and an item with no data
  (e.g. no GPU reading) is skipped. If the line is too wide for the panel (portrait
  mode, long lists) it shrinks to the small font and then drops the last items.
- `music_progress = false` hides the bar and times. They only appear when the
  player reports the track length; some players don't.
- If the player provides no cover, a stylised record is drawn instead.
- **Windows**: cover, title and position come from the system media controls
  (the same source as the NOW PLAYING line), so any player that shows up in the
  Windows volume/media pop-up works — Spotify, browsers, most players.
- **Linux**: needs `playerctl` (as for NOW PLAYING); covers are loaded from the
  player's `file://` or `https://` art URL.
- The font only has uppercase letters without accents, so titles appear in capitals.

```ini
music_screen = true
# optional: the background and the spectrum look
music_bg = gradient          # gradient | blur | color | solid | none
music_bg_brightness = 40
music_stats = cpu, gpu, ram, net     # footer line; none = off
music_spectrum_color = cover         # cover | main | #RRGGBB | fire, ocean...
spectrum_style = mirror
spectrum_palette = neon

# a softer blurred cover instead of the gradient
# music_bg = blur
# music_bg_blur = 60
# music_bg_brightness = 45
# music_bg_fit = center
```

## Pixel game (mini platformer under the clock)

| Key | CLI | Values | Default |
|---|---|---|---|
| `pixel_game` | `--pixel-game` | `true`/`false` | `true` |
| `pixel_game_hero` | `--pixel-game-hero` | `knight` / `cat` / `both` | `both` |
| `pixel_game_height` | `--pixel-game-height` | `20`-`70` (% of the area) | `46` |
| `pixel_game_hud` | `--pixel-game-hud` | `true`/`false` | `true` |

On the **default screen** (and on `default2`, the one with per-item styling) a strip of
pixel-art game is drawn **under the clock**: the clock shrinks to make room, and the game
sits just above the info line when that is at the bottom (below it when the info is on
top). A little knight or cat runs along a scrolling landscape and jumps over rocks, bushes,
crates, slimes and holes by itself. It never shows on the preset layout panels, the music
screen or the in-game dashboard, and it needs the clock to be shown (`hide = clock` turns it off too).

The world reacts to what your computer is doing:

- **CPU load** sets the running speed; above 80 % the hero sprints and kicks up dust.
- **Music**: while sound plays the hero hops on the bass and little notes float up.
  (On the default screen the spectrum then takes the clock's place above the game.)
- **Network bursts** drop a row of coins to collect; **disk bursts** drop a treasure chest.
  The counter in the top-left corner (`pixel_game_hud`) shows the coins collected since start.
- **On the hour** there are fireworks and a victory dance.
- **The sky follows the real time**: dawn, day with sun and birds, dusk, night with moon and stars.
- **The weather** (the same data as the `weather` item) decides sun / partly cloudy / overcast,
  rain, snow, fog and thunderstorms with lightning. Without weather data the sky is clear.
- The knight cuts slimes down when running slowly; the cat just jumps. With `both`
  they take turns every 5 minutes (with a little puff of smoke).

`pixel_game_height` is the share of the free area the strip takes: more makes the game
bigger and the clock smaller. If the area is too short for it (a very tall info block, a
tiny panel) the game is simply not drawn.

**Frame rate:** an animation needs smooth frames, so while the game is on screen the
idle screen runs at `--active-fps` (15 by default) instead of `--idle-fps` (2). Drawing the
game itself is cheap (about 0.3 ms per frame); the cost is JPEG-encoding and sending more
frames to the panel. If you prefer the lowest possible load, set `pixel_game = false`.

```ini
pixel_game = true
pixel_game_hero = cat         # knight | cat | both
pixel_game_height = 50
pixel_game_hud = false
```

## Positions

Anywhere a "position" is accepted (`status_position`, `clock_position`,
`spectrum_position`, `background_position`, and every `<item>_position`),
it's one of a 3×3 grid:

```
top-left      top      top-right
center-left   center   center-right
bottom-left   bottom   bottom-right
```

| Key | CLI | Default |
|---|---|---|
| `status_position` | `--status-position` | `top-left` |
| `clock_position` | `--clock-position` | `center` |
| `spectrum_position` | `--spectrum-position` | `center` |
| `spectrum_width`/`spectrum_height` | `--spectrum-width/-height` | `100` — `1`-`100`, % of the available area |

```ini
status_position = bottom-left
clock_position = top-right
spectrum_position = center
spectrum_width = 70
spectrum_height = 60
```

## Info block style

| Key | CLI | Values | Default |
|---|---|---|---|
| `status_style` | `--status-style` | `auto`, `lines`, `list`, `items` | `auto` |

`lines` packs everything into up to 3 long lines (classic landscape look);
`list` is a short vertical list (handy in portrait, or when pinned to a
corner); `items` is per-item mode. `auto` picks `lines`/`list` based on
orientation. You don't normally need to set `items` explicitly — setting any
`<item>_*` option (see [Per-item control](#per-item-control)) switches to it
automatically.

```ini
status_style = list
status_position = bottom-left
```

## Name of the processor and of the graphics card

| Key | CLI | Values | Default |
|---|---|---|---|
| `show_cpu_name` | — | `true` / `false` | `false` |
| `show_gpu_name` | — | `true` / `false` | `false` |
| `device_name_style` | — | `short`, `full`, `model` | `short` |
| `cpu_name` | — | any text | empty (found by the program) |
| `gpu_name` | — | any text | empty (found by the program) |

The program reads the model of the processor and of the graphics card by itself (the card with the
most memory of its own, so not the one inside the processor) and, with `show_cpu_name` /
`show_gpu_name`, adds it to the label: `CPU Ryzen 7 9800X3D`, `GPU RTX 5070 Ti`. This works on the
`tiles` (the CPU and GPU tiles), `deck`, `cards`, `orbit` and `console` screens and on the widgets
of the classic layouts; the three styles are `short` (`Ryzen 7 9800X3D`, `RTX 5070 Ti`), `full`
(`AMD Ryzen 7 9800X3D`, `NVIDIA GeForce RTX 5070 Ti`) and `model` (`9800X3D`, `RTX 5070 Ti`, for the
narrow places: a long name is cut where there is little room). In your own [free layouts](#free-layouts--design-your-own-screen)
the texts `{cpu_name}` and `{gpu_name}` give the name whatever the two switches say. If the name found
is wrong, or you want another text, write it in `cpu_name` / `gpu_name`. The name is read once, in
the background, so it can appear a moment after the program starts. In the settings editor: *What to
show*; the two texts are under *System* (and are not shared with a design).

## Brightness

| Key | CLI | Values | Default |
|---|---|---|---|
| `brightness` | `--brightness` | `0`-`100` | `100` |

Software dimming — the LY protocol has no brightness command, so the image is
darkened before being sent.

### Night mode

| Key | CLI | Values | Default |
|---|---|---|---|
| `night_mode` | `--night-mode` | `true` / `false` | `false` |
| `night_start` | `--night-start` | `HH:MM` | `23:00` |
| `night_end` | `--night-end` | `HH:MM` | `07:00` |
| `night_brightness` | `--night-brightness` | `0`-`100` | `20` |

Between `night_start` and `night_end` the picture is dimmed to `night_brightness` instead of
`brightness` (never brighter than `brightness`). The night may cross midnight (`23:00` to `07:00`),
or be inside a day (`09:00` to `17:00`); equal times mean "never". The time is the PC's local time.
Off by default, and when it is off nothing is checked. It applies live when the file is saved.

```ini
night_mode = true
night_start = 23:00
night_end = 07:00
night_brightness = 15
```

## Alerts

| Key | CLI | Values | Default |
|---|---|---|---|
| `alert_cpu_temp` | `--alert-cpu-temp` | `0`-`150` (°C, `0` = off) | `0` |
| `alert_gpu_temp` | `--alert-gpu-temp` | `0`-`150` (°C, `0` = off) | `0` |
| `alert_cpu_load` | `--alert-cpu-load` | `0`-`100` (%, `0` = off) | `0` |
| `alert_gpu_load` | `--alert-gpu-load` | `0`-`100` (%, `0` = off) | `0` |
| `alert_ram` | `--alert-ram` | `0`-`100` (% of memory used, `0` = off) | `0` |
| `alert_delay` | `--alert-delay` | `0`-`600` (seconds) | `3` |
| `alert_color` | `--alert-color` | a color | red |

When a reading stays **above its limit for `alert_delay` seconds**, the whole screen gets a pulsing
border and a bar at the top with the reading (`CPU TEMP 91C`), drawn on top of every screen. A short
spike never triggers it. The alert clears when the reading falls 2 degrees (or percent) below the
limit, so it does not flicker around the limit. A reading that is not available on your PC (for example
a temperature the sensor cannot read) never raises an alert. If several limits are exceeded, the first
one in the table above is shown.

Every limit is `0` (off) by default, and with all limits off nothing is read or drawn. Games use the
GPU fully, so `alert_gpu_load` is better left off unless you use the PC for something else. It applies
live when the file is saved.

```ini
alert_cpu_temp = 90
alert_ram = 95
alert_delay = 5
alert_color = 255,160,0
```

## Profiles

| Key | CLI | Values | Default |
|---|---|---|---|
| `profile` | `--profile` | the name of a profile | none |
| `profile_key` | `--profile-key` | a hotkey such as `ctrl+alt+p` or `shift+f9` *(restart, Windows)* | none |
| `profile_rules` | `--profile-rules` | `program=profile, program=profile` *(Windows)* | none |

A profile is a few settings that are laid over your configuration file **while it is in use**, and that you can switch at any moment without touching the file: another layout and brightness for gaming, a quiet theme for work, a dim one for the evening. It is a text file `profiles/<name>.profile` in a `profiles` folder next to the configuration file, with `key = value` lines:

```ini
# profiles/gaming.profile
layout = gaming
brightness = 100
theme = neon
```

- **What the profile says wins** over the configuration file (and over the theme's defaults); the command line still wins over everything. What it does not say stays as in the file.
- Only settings that **apply live** can be in a profile (not the ones marked "needs a restart" in the editor): switching never needs a restart. A file with anything else is refused, with the key named.
- Names: lowercase letters, digits, `-` and `_` (up to 40); `none` means no profile.

**Which profile is in use**, in this order: (1) the one a **rule** gives to the program in the foreground, (2) the one chosen **by hand**, (3) `profile = name` in the configuration file, (4) none.

- **By hand**: the tray menu (*Profile*, Windows), the settings editor (*Screens → Profiles → Use*) or the hotkey. The choice is saved in `profiles/active`, not in your configuration file, and `trofeo_lcd` follows within a second. *No profile* is also a choice; *Let the file decide* in the editor forgets the choice.
- **Hotkey** `profile_key = ctrl+alt+p`: every press goes to the next profile (none → first → … → last → none). Modifiers `ctrl`, `alt`, `shift`, `win`; keys `f1`-`f12`, `a`-`z`, `0`-`9`, `printscreen`; a letter or digit needs a modifier. A restart is needed to change it. Windows only.
- **Rules** `profile_rules = mygame.exe=gaming, code.exe=work`: while that program (the name of its `.exe`, case does not matter) is the one in the foreground, its profile is used. The profile goes back **5 seconds after** leaving the program, so a quick Alt-Tab does not make the screen flip. Windows (on Linux under X11 the program name is found too). Checked every 2 seconds, and only when there are rules.

In the settings editor, *Screens → Profiles* lists the profiles, makes a new one (*Fill with the settings I changed* starts from what your file says; remove the lines you do not want) and edits the existing ones. Nothing runs while there are no profiles and none of the three keys is set.

## Themes

| Key | CLI | Values | Default |
|---|---|---|---|
| `theme` | `--theme` | `none`, `midnight`, `ocean`, `sunset`, `forest`, `ember`, `neon`, `matrix`, `mono` | `none` |

A theme gives a whole look in one line: an animated background, the text, clock and spectrum colors,
the dashboard colors and the panel opacity. A theme only supplies **defaults**: every setting you write
in the file (or on the command line) wins over it, so a theme is a starting point to adjust — for
example `theme = ocean` and `clock_color = #FFD000` keeps everything from *ocean* except the clock.
A theme never touches files, folders or online settings. `none` (the default) changes nothing.
It applies live when the file is saved.

```ini
theme = ocean
clock_color = #FFD000
```

### Your own themes — save, export, share, import

In the settings editor, **Share your design** has a block **Your themes**: type a name and press **Save my look as a theme**. The look you have made (a built-in theme and your changes on top of it included) is written to `themes/<name>.theme`, in a `themes` folder next to your configuration file. Then `theme = <name>` brings it back (the *Theme* setting lists your themes after the built-in ones).

A theme file is plain text, `key = value` lines of the look, so you can also write or edit one by hand:

```ini
# themes/gold.theme
background_effect = plasma
effect_palette = sunset
clock_color = #FFD000
panel_opacity = 30
```

- Only the **look** can be in a theme: no files, folders, weather city, sensors or system settings (a file that has them is refused, with the key named). `theme` itself cannot be in a theme.
- A name is lowercase letters, digits, `-` and `_` (up to 40) and cannot be the name of a built-in theme.
- As with the built-in themes, what is written in the configuration file wins over the theme.
- **To give a theme to someone:** press **Copy the text** next to it (a message, a forum post), or send the file. The other person pastes the text in **Import a design**, types a name and presses **Import as a theme**, or presses **Import a theme file...** and picks the file; it is saved in their `themes` folder.
- **To post it in the gallery:** after taking the picture, **Save my look as a theme file to attach** writes `<name>.theme.txt` next to the picture (GitHub does not accept `.theme` files, hence the `.txt`); drag it into the *Theme file* box of the gallery page. Whoever downloads it imports it with **Import a theme file...** (the name is taken from the file name).
- In the settings text of a gallery post, a theme of your own is written out as its settings (others do not have your file); a built-in theme stays `theme = name`.

**The background picture of a theme.** A theme can have a picture of its own as the background. It is a separate file next to the theme: `themes/<name>.background.jpg`. When it is there, `theme = <name>` also sets `background` (as always, a `background` written in your configuration file wins).

- **Save my look as a theme** (and **Save my look as a theme file to attach**) copies the picture you use as `background` (or the one of the theme in use) next to the theme. It is made smaller first (the long side at most 1920 px, saved again as a JPEG, so it is light enough for GitHub and whatever a camera hides in a picture is dropped). Only a **still picture** (jpg, png, webp, bmp) is taken: a video or a GIF is not shared, and the message says so. The animated *effects* (`background_effect`) and the solid color, darkening, fit and position are in the theme anyway.
- Under **Your themes**, a theme with a picture says *+ background*. **Background picture...** picks a picture for a theme (also for one you imported), **No background** takes it away.
- **To post it in the gallery:** drag `name.background.jpg` into the *Background picture* box of the form, together with the theme file. It becomes public like the screen picture, so use one you may show.
- **To use one from the gallery:** download the theme file and the picture into the **same folder**, then **Import a theme file...** picks the picture by itself (`name.theme.txt` + `name.background.jpg`). If it is missing, put it there and import again, or use *Background picture...*. Pasting the text of a theme cannot bring a picture.

## DeepCool integration *(restart required)*

| Key | CLI | Values | Default | In `trofeo.conf`? |
|---|---|---|---|---|
| `deepcool` | `--no-deepcool` (flag) / `--deepcool <bool>` | `true`/`false` | `true` (enabled) | yes |
| — | `--deepcool-update-ms` | `100`-`2000` | `1000` | **CLI only** |

Sends CPU temperature/usage/power/frequency to a DeepCool cooler/case display
over HID, on a background thread. Harmless to leave on even without a
DeepCool device attached (it just won't find one and stays idle).
`deepcool_update_ms` (the send interval) is a command-line-only tuning knob —
there's no matching config-file key for it.

```ini
deepcool = false          # never touch a DeepCool display
```

### What the case display shows (CH170 / CH270 / CH690 DIGITAL) — applies live

| Key | Values | Default |
|---|---|---|
| `deepcool_source` | the section: `cpu` \| `gpu` (temperature, power, usage and clock of the GPU) \| `alternate` (the CPU phases, then the GPU, in turn) | `cpu` |
| `deepcool_mode` | `freq` (the CPU frequency) \| `fan` (the fan speed, RPM) \| `alternate` (the two in turn) | `freq` |
| `deepcool_fan` | the fan for the RPM: `cpu` \| `case` \| `pump` \| `gpu` \| `both` (CPU fan and case fans in turn) | `cpu` |
| `deepcool_alternate` | seconds before it switches (also between CPU and GPU), `2`-`120` | `6` |

The RPM comes from [LibreHardwareMonitor](#fans-and-sensors-librehardwaremonitor); with no reading the
display shows `0`. With `deepcool_mode = alternate` and `deepcool_fan = both` the display cycles
frequency, CPU fan, case fans. The display protocol for the fan is not documented by DeepCool: the
number is sent in the place of the frequency and in the two bytes after it; if it does not appear on
your model, please report it. Other DeepCool models (coolers, CH360/CH560, CH510) have no RPM field.

`deepcool_mode` and `deepcool_fan` only apply to the CPU section. The GPU section is sent in the
display's GPU fields; the PSU section of the display is not supported.

```ini
deepcool_source = alternate
deepcool_mode = alternate
deepcool_fan = case
deepcool_alternate = 8
```

## In-game FPS dashboard *(restart required)*

| Key | CLI | Values | Default |
|---|---|---|---|
| `fps_monitor` | `--fps-monitor` | `true`/`false` | `true` |
| `perf_log` | `--perf-log` | `true`/`false`: once a minute, a line in `trofeo-perf.txt` (`trofeo-perf-N.txt` for the screen N) next to the program with where the time went (audio, sensors, drawing, USB write, the FPS events), the screens shown, the frames a second, and the processor and memory of the program, plus the threads of the program that used at least 2% of a core in that minute, by name; a busy minute (5% or more of the PC) is marked. Off = nothing is measured; the file is renamed `.old` past 1 MB. Applies without a restart | `false` |
| `fps_driver_divisor` | config file only, applies live | `1`-`10`: divides only the Radeon driver's FPS (see below) | `1` |
| `fps_source` | config file only, applies live | `auto` (the frames counted through ETW, else the Radeon driver's figure), `etw` (only the first), `driver` (only the Radeon driver's: exclusive-fullscreen games) | `auto` |

Measures FPS for any DirectX 9-12 game via ETW. **Requires running as
Administrator** — without it, FPS just won't populate (nothing else breaks).
Native Vulkan/OpenGL games usually aren't covered (some drivers route their presents through DXGI, and then they are).
On Radeon cards the driver also reports an FPS of its own. `auto` shows the ETW count, except that when it reads
more than 1.6 times the driver's figure (a test on an RX 6700 XT found 2.1 Present calls per displayed frame, from two threads on
one swap chain) the driver's figure is shown, because that one counts what is displayed. Present calls made with `DXGI_PRESENT_TEST`
(a window check that draws nothing) are never counted, and the driver's figure is the median of its last five readings, since it
occasionally jumps. With frame generation the driver's figure is higher than the game's, so the ETW count is kept.

Some games give Windows no frame events at all (exclusive-fullscreen DX9 games: a test with MudRunner saw none), so only the
driver's figure is left, and there it can read double (122 for a game capped at 60). `fps_driver_divisor = 2` halves the
driver's figure (and only that: the ETW count is never divided). Leave it at `1` unless a game you play shows double; if it does
only in some games, a window or borderless mode usually brings the frame events back and the figure is right again.

**If the number is wrong** (for example exactly double): close `trofeo_lcd`, start `trofeo_lcd.exe --fps-diag` as
administrator, put the game in front for the 20 seconds it runs, and send the output. It prints, once a second, the
events the program receives for the game (raw `Present_Start`s, how many of them are `DXGI_PRESENT_TEST` calls, the frames left
after those and nested calls are removed, the ETW result, the driver's figure and the figure the screen would show),
and at the end the `Flags` and `SyncInterval` of the calls and how many each thread made, which shows which source is off. The dashboard itself (FPS + GPU +
CPU + RAM while a game is in the foreground) is controlled by the `dashboard`
element in `show`/`hide`, independent of whether `fps_monitor` succeeds.

## The automatic gaming screen *(applies live)*

While the GPU stays busy the screen switches by itself to the in-game dashboard (FPS, GPU, CPU, RAM), the track
title is replaced by the name of the program in the foreground, and the music card gives way. These keys decide
when that happens; all of them are in the settings editor (section "Gaming screen").

| Key | CLI | Values | Default |
|---|---|---|---|
| `gaming_screen` | `--gaming-screen` | `true` / `false` (`false`: the screen never switches by itself, your own screen — for example a `tiles` layout with the FPS — stays while you play) | `true` |
| `gaming_gpu_percent` | `--gaming-gpu-percent` | `1`-`100`: the GPU usage (%) above which the PC counts as gaming | `50` |
| `gaming_delay` | `--gaming-delay` | `0`-`60` seconds the GPU must stay above it before the screen switches (a spike of a second on the desktop no longer flashes the gaming screen; `0` = at once, as before 2.9.1) | `3` |
| `gaming_hold` | `--gaming-hold` | `0`-`120` seconds the dashboard stays after the GPU drops (a short dip in a game does not drop it) | `5` |

`hide = dashboard` also removes the dashboard, but `gaming_screen = false` is the clearer switch: it also keeps the
track title and the music card as they are while you play.

## OpenRGB sync — command-line only *(restart required)*

| CLI | Values | Default |
|---|---|---|
| `--openrgb-device <NAME>` | partial, case-insensitive device name | disabled |
| `--openrgb-poll-ms <N>` | milliseconds | `300` |

There's no `trofeo.conf` key for either of these — they only work as
command-line flags (e.g. in a shortcut's target, or a launch script).

Syncs the EQ spectrum color with an OpenRGB device's current color (polling —
not a live registration, so fast animated effects on the source device won't
be reflected smoothly). Requires OpenRGB running with **Settings → SDK
Server → Enable**. Until a matching device is found, falls back to `color`.

```
trofeo_lcd.exe --openrgb-device Aorus --openrgb-poll-ms 200
```

## Weather

| Key | CLI | Values | Default | Restart? |
|---|---|---|---|---|
| `weather_city` | `--weather-city <NAME>` | any city name | auto-detect from public IP | **yes** |
| `weather_unit` | `--weather-unit` | `c`/`celsius`, `f`/`fahrenheit` | `c` | no |

Current temperature + a small pixel-art condition icon, from
[Open-Meteo](https://open-meteo.com/) (free, no key). Two independent ways to
show it: as a `weather` line in per-item mode (`default2`/`items`) — where
`show`/`hide = weather` turns that line on/off, alongside `weather_size`/
`weather_position`/`weather_color`/`weather_backdrop` — and/or as its own big
panel (`layout = weather`), which always shows once that layout is active,
regardless of `show`/`hide` (same as every other panel layout). While the
network is unreachable or before the first successful fetch, it just shows
"N/A" instead of blocking anything else.

The `weather` panel additionally shows a **7-day forecast strip** below the
current conditions — one column per day with the abbreviated day name, a
small condition icon, the high/low temperature (in whatever `weather_unit`
picks) and, when the model provides it, the rain probability. It comes from
the same request as the current conditions, so there's nothing extra to
configure; a day is simply omitted if Open-Meteo doesn't have data for it. In
portrait mode the columns automatically shrink to fit the narrower panel.

```ini
weather_city = Milano
weather_unit = f
layout = default, weather:5
```

## Pi-hole

The statistics of a [Pi-hole](https://pi-hole.net) (version 6) on your network: the queries of the last 24 hours, how many were blocked, the share blocked, and how many domains are on the block lists. Nothing happens until you give the address; then you can use it in three ways: a **screen of its own** (seven designs), a **panel or tile** next to the CPU and the GPU in the classic screens, or **texts and bars** in your own layouts.

```ini
pihole_url      = http://192.168.178.10:8080
pihole_password = your-app-password
layout          = pihole
```

| Key | Values | Default |
|---|---|---|
| `pihole_url` | the address you open in the browser, for example `http://192.168.1.2:8080` (`http://` is added if missing, a trailing `/admin` is ignored). Empty = no Pi-hole | empty |
| `pihole_password` | the password, best an **app password** (Pi-hole: *Settings → Web interface / API → Configure app password*). Empty = your Pi-hole has no password | empty |
| `pihole_interval` | seconds between two refreshes, `5`-`3600` | `15` |
| `pihole_timeout` | seconds to wait for Pi-hole to answer, `1`-`60` | `5` |

All four **need a restart**. In the settings editor they are in the *Pi-hole* section (the password is shown as dots). A password with a `#` in it must be written in double quotes (`pihole_password = "ab#cd"`; the editor does not accept quotes inside a password).

**How it talks to Pi-hole.** The program logs in once (`POST /api/auth`), keeps the session id and sends it with every refresh (`GET /api/stats/summary`, header `X-FTL-SID`). Only when Pi-hole answers `401` (the session has expired) does it log in again, once, and ask again; it never logs in at every refresh, so the sessions Pi-hole allows are not used up. If the login is refused, or Pi-hole says *too many requests*, it waits at least a minute before trying again. This happens on a thread of its own: a Pi-hole that is slow or switched off never slows the screen. The address and the password are only in your configuration file, not in the program.

**The screens.** `layout = pihole` and the others are [free layouts](#free-layouts--design-your-own-screen) that come with the program (landscape and portrait), so they can be rotated with the other screens (`layout = pihole:10, default`), copied in the layout builder and changed:

| Name | What it shows |
|---|---|
| `pihole` | a big ring with the share of blocked queries, queries / blocked / domains on the lists in a row, allowed, cached, forwarded and clients below |
| `pihole-cards` | four cards: queries, blocked, share blocked (with a bar) and domains on the lists |
| `pihole-ring` | one big ring in the middle with the share, the queries on the left and the blocked ones on the right *(the colours flow)* |
| `pihole-console` | a pixel-font readout, one line per figure, a bar for the share |
| `pihole-minimal` | the share blocked, huge and light, one quiet line under it |
| `pihole-light` | a light page with the figures in ink and one red accent |
| `pihole-flow` | three wide bars whose colours flow: blocked, answered from cache, forwarded *(animated)* |

![pihole](img/layout-pihole.png)
![pihole-cards](img/layout-pihole-cards.png)
![pihole-ring](img/layout-pihole-ring-animated.gif)
![pihole-console](img/layout-pihole-console.png)
![pihole-minimal](img/layout-pihole-minimal.png)
![pihole-light](img/layout-pihole-light.png)
![pihole-flow](img/layout-pihole-flow-animated.gif)

**In the classic screens.** `pihole` is a panel of `deck`, `cards`, `orbit` and `console`, and a tile of `tiles`, like `cpu` or `weather`:

```ini
layout = deck
deck = cpu, gpu, pihole, clock

layout = tiles
tiles = clock, cpu | pihole, gpu | ram, net
```

The big number is the share blocked; the small ones are the queries, the blocked ones and the domains on the lists, and the rings of `orbit` show blocked, answered from cache and forwarded.

![the Pi-hole panel in deck, cards, orbit and console](img/pihole-panels.png)

**In your own layouts.** In the text of a free layout and in the layout builder:

| Text | What it is |
|---|---|
| `{pihole_queries}` | queries in the last 24 hours |
| `{pihole_blocked}`, `{pihole_allowed}` | blocked, and not blocked |
| `{pihole_percent}` | share blocked, with the `%` |
| `{pihole_cached}`, `{pihole_forwarded}` | answered from the cache, forwarded upstream |
| `{pihole_cached_percent}`, `{pihole_forwarded_percent}` | the same as a share of the queries |
| `{pihole_domains}` | domains on the block lists |
| `{pihole_clients}` | clients that asked something |
| `{pihole_status}` | `ONLINE`, `WAIT` (no answer yet), `LOGIN?` (the password was refused) or `OFFLINE` |

Big numbers are shortened (`123K`, `1.06M`). A bar or a ring can show `value=pihole_percent`, `value=pihole_cached_percent` or `value=pihole_forwarded_percent` (0-100):

```ini
text  x=4 y=20 size=4 color=#FF4D5E text="PI-HOLE  {pihole_status}"
text  x=4 y=45 size=14 font=smooth weight=light text="{pihole_percent}"
text  x=4 y=75 size=3 text="{pihole_blocked} of {pihole_queries}   {pihole_domains} domains"
bar   x=4 y=88 w=60 h=3 value=pihole_percent color=#FF4D5E color2=#FFB84A flow=5
```

While Pi-hole cannot be reached the last figures stay on the screen and the status says so; before the first answer there is `--`. The pictures made by the settings editor and by `--preview-png` show sample figures.

**If nothing shows up**: `--` and `WAIT` for more than a few seconds mean no answer (check the address from the PC: `http://<address>/api/info/version` should answer; with Docker use the port you published, not 80); `LOGIN?` means the password was refused (an app password is the best choice). Pi-hole 5 has no such API: only version 6 works.

## Ticker

| Key | CLI | Values | Default | Restart? |
|---|---|---|---|---|
| `ticker_source` | — (config-file only) | one or more sources, comma-separated | none (ticker disabled) | **yes** |
| `ticker_refresh_min` | — (config-file only) | `1`-`1440` (minutes) | `10` | **yes** |
| `ticker_position` | `--ticker-position` | a [position](#positions) | `bottom` |  no |
| `ticker_size` | `--ticker-size` | `1`-`30` | `3` | no |
| `ticker_color` | `--ticker-color` | a [color](#colors) | follows `text_color` | no |
| `ticker_backdrop` | `--ticker-backdrop` | `true`/`false` | follows `text_backdrop` | no |
| `ticker_width` | `--ticker-width` | `1`-`100` (% of the screen) | `100` | no |

Scrolling headlines (news, or literally anything else) from one or more
sources, refreshed on a background thread — same idea as the weather module,
but you control what feeds it. Each entry in `ticker_source` can be:

- an **RSS/Atom feed URL** (`http://`/`https://`): headlines are taken from
  each item's `<title>`;
- **any other URL**: not a feed, so each non-empty line of the response
  becomes one ticker item — a simple way to point it at your own script,
  webhook, or plain-text endpoint without a dedicated integration;
- a **local file path**: each non-empty line (not starting with `#`) is one
  item, re-read on every refresh — handy if a script of yours writes its own
  text file.

Multiple sources are combined into one pool (up to 30 items; very long items
are truncated). There are two independent ways to display it, and you can use
either or both together:

- a scrolling line (a "chyron", like a news channel) drawn on top of
  whatever else is on screen — turned on/off with `show`/`hide = ticker`,
  positioned and styled with the `ticker_*` keys above;
- a dedicated full panel (`layout = news`), like any other [preset
  layout](#preset-layouts).

If no fetch has succeeded yet (first startup, or the sources are
unreachable), the ticker line/panel simply shows nothing — nothing else in
the program is affected. `ticker_source` and `ticker_refresh_min` need a
restart because they re-spawn the background fetch thread, same as
`weather_city`; everything else in this section applies live.

```ini
ticker_source = https://www.ansa.it/sito/ansait_rss.xml
ticker_refresh_min = 10
show = ticker
ticker_position = bottom
ticker_color = #FFC800

# Combine an RSS feed with your own text file:
ticker_source = https://example.com/feed.xml, C:\ticker\notes.txt

# Dedicated full-screen panel, rotating with the standard screen:
layout = default, news:20
```

## Per-item control

Every info item can be turned on/off individually with `show`/`hide`
(element names: `cpu, gpu, uptime, time, date, mem`/`ram, net, disk, volume,
nowplaying, weather, fps` — `fps` is off unless asked, see [the FPS item](#what-to-show--show--hide)) and, independently, styled on its own. **Setting any one
of the options below switches the info block into per-item mode** (same as
`layout = default2`); items placed at the same position stack automatically.

| Option | Values | Default |
|---|---|---|
| `<item>_size` | `1`-`30` | `3` |
| `<item>_position` | a [position](#positions) | follows `status_position` |
| `<item>_color` | a [color](#colors) | follows `text_color` |
| `<item>_backdrop` | `true`/`false` | follows `text_backdrop` |

`ram_*` also works as an alias for `mem_*`.

```ini
cpu_size = 5
cpu_color = #FFC800
cpu_position = top-left

ram_size = 2
ram_position = bottom-left

gpu_size = 4
gpu_position = top-right

weather_size = 3
weather_position = bottom-right
weather_color = #60B0E0
weather_backdrop = true

nowplaying_position = bottom
```

Two options are specific to the `nowplaying` item, since the track title
scrolls:

| Key | Values | Default |
|---|---|---|
| `nowplaying_label` | `true`/`false` | `true` |
| `nowplaying_width` | `1`-`100` (% of the screen) | `100` |

```ini
nowplaying_label = false   # drop the "NOW PLAYING:" prefix, title only
nowplaying_width = 40      # cap the track's width so it can't cover neighbors
```

The track always scrolls without overlapping items that share its row —
`nowplaying_width` just lets you reserve less room for it up front.

## Units

| Key | CLI | Values | Default |
|---|---|---|---|
| `net_unit` | `--net-unit` | `kb`, `mb`, `auto` | `kb` |
| `mem_unit` (or `ram_unit`) | `--mem-unit` | `mb`, `gb` | `mb` |
| `percent_decimals` | `--percent-decimals` | `0`, `1` | `0` |

`auto` for network shows KB/s below 1 MB/s, then switches to MB/s.
`percent_decimals` adds one decimal place to every CPU/GPU/RAM usage
percentage shown anywhere in the program (`37%` → `37.4%`) — capped at 1,
since a second decimal (`37.42%`) is just noise at this panel's size.

```ini
net_unit = auto
mem_unit = gb
percent_decimals = 1
```

## Fade between screens

| Key | CLI | Values | Default |
|---|---|---|---|
| `screen_fade_ms` | `--screen-fade-ms` | `0`-`5000` (milliseconds, `0` = off) | `0` |
| `screen_fade_style` | `--screen-fade-style` | `cross` / `black` | `cross` |

Whenever the screen on the display changes — the layout rotation moves to the next layout, the music screen starts or ends, the gaming screen starts or ends, the spectrum replaces the clock — the old picture melts into the new one instead of cutting. `screen_fade_ms` is the length of the fade: `300`–`800` feels natural. `0` (the default) switches the feature off completely: nothing is copied or blended, so it costs nothing. `screen_fade_style = cross` dissolves one picture into the other; `black` fades the old one out to black and then fades the new one in. The program draws at its active frame rate during a fade so it looks smooth, then goes back to the idle rate. The update banner is not part of the fade. Applies live when the file is saved.

```ini
screen_fade_ms = 600
screen_fade_style = cross
```

## Big clock

| Key | CLI | Values | Default |
|---|---|---|---|
| `clock_format` | `--clock-format` | `24h` / `12h` | `24h` |
| `clock_ampm` | `--clock-ampm` | `true`/`false` (only with `12h`) | `true` |
| `clock_time_size` | `--clock-time-size` | `1`-`60` | `20` |
| `clock_date_size` | `--clock-date-size` | `1`-`30` | `6` |
| `clock_backdrop` | `--clock-backdrop` | `true`/`false` | follows `text_backdrop` |

`clock_format = 12h` writes the time as `2:05:09 PM` on **every** clock of the program: the big clock, the status line, the clock layouts, the tiles, `deck` / `cards` / `orbit` / `console`, the gaming, Steam and music screens, and the `time` item of the music footer. `clock_ampm = false` drops the AM / PM (`2:05:09`). The date is not affected.

```ini
clock_format = 12h
clock_time_size = 28
clock_date_size = 8
clock_backdrop = true
```

## Panel transparency / backdrops

| Key | CLI | Values | Default |
|---|---|---|---|
| `panel_opacity` | `--panel-opacity` | `0`-`100` | `100` |
| `text_backdrop` | `--text-backdrop` | `true`/`false` | `false` |

`panel_opacity` is the background opacity of preset-layout panels and the
in-game dashboard (`100` = solid, `0` = outline only, background shows
through). `text_backdrop` puts a panel behind the status lines and the big
clock on the standard screen, at the same opacity as `panel_opacity`.
Individual `<item>_backdrop` and `clock_backdrop` override it per element.

```ini
panel_opacity = 55
text_backdrop = true
background = C:\Pictures\bg.jpg
```

## Free layouts — design your own screen

A free layout is a screen you design yourself, from elements placed anywhere: texts with live values, bars, rings, rectangles and pictures. Use it by its name in the list of screens, like any other:

```ini
layout = default, my-screen:20
```

It is a text file `layouts/<name>.layout` in a `layouts` folder next to the configuration file. The **settings editor has a visual builder** for it (*Screens → Layout builder*), that reads and writes the same file; or write it by hand. One element per line, `kind key=value ...`, texts in quotes, `#` starts a comment line:

```ini
# layouts/my-screen.layout
rect  x=0 y=0 w=100 h=100 color=#101820
text  x=50 y=14 anchor=c size=16 color=#00C8FF text="{time}"
text  x=4  y=52 size=4 text="CPU {cpu}  {cpu_temp}"
bar   x=4  y=68 w=44 h=8 value=cpu_temp hot=80
ring  x=80 y=62 w=30 h=70 anchor=c value=gpu text="{gpu}"
```

- **Positions and sizes are percentages of the screen** (`x`, `y`, `w`, `h`), so the same file fits a landscape and a portrait panel. `x`, `y` is where the `anchor` point of the element goes: `tl` (top left, the default), `t`, `tr`, `l`, `c` (centre), `r`, `bl`, `b`, `br`.
- **Elements are drawn in the order of the file** (the last one is on top), over the background of the configuration.
- `text`: `text="..."`, `size` (the scale of the font, 1-80), `color`, `font` (`pixel` or `smooth`) and `weight` (`light`, `regular`, `medium`; for the smooth font); `w` is an optional limit of the width (a longer text is made smaller). Inside the text `{name}` is replaced with a live value: `{cpu}` `{gpu}` `{ram}` `{cpu_temp}` `{gpu_temp}` `{gpu_hotspot}` `{cpu_power}` `{gpu_power}` `{cpu_mhz}` `{cpu_freq}` `{fps}` `{ram_used}` `{ram_free}` `{ram_total}` `{net_down}` `{net_up}` `{disk_read}` `{disk_write}` `{song}` `{time}` `{time_short}` `{date}` `{weather_temp}` `{weather_city}` `{cpu_name}` `{gpu_name}`, and, with a [Pi-hole](#pi-hole), `{pihole_queries}` `{pihole_blocked}` `{pihole_percent}` `{pihole_domains}` and more. A value that is not available on your PC shows `--`.
- `bar`: `w`, `h`, `value=` one of `cpu gpu ram cpu_temp gpu_temp gpu_hotspot cpu_power gpu_power cpu_mhz fps pihole_percent pihole_cached_percent pihole_forwarded_percent`, `min` (0) and `max` (the usual maximum of the value), `color` (default: by level), `back` (the track), `color2` (a second color: the filled part runs from `color` to it) and `flow` (seconds per loop of a gradient that flows along; 0 = still), `hot=` and `hot_color=` (from that value up the bar takes that color).
- `ring`: like `bar` (`w`, `h` give the size, the ring is a circle in it), plus `thick` (% of the radius) and `text` (shown in the middle, sized to fit).
- `rect`: `w`, `h`, `color`, `opacity` (0-100) and `radius` (rounded corners, 0-50, a % of the shorter side; 50 is a pill).
- `calendar`, `weather`, `forecast`: the month, the weather now and the next days. See [Calendar and weather](#calendar-and-weather).
- `cozy`: a fire, falling snow, a string of lights, smoke, fireflies, flying cars, sea waves, the northern lights, bubbles, fish or a little train. See [Cozy scenes](#cozy-scenes).
- `procs`: the programs that use the most processor or memory, live: `sort=cpu` (default) or `sort=ram`, `count` (how many, 0 = `top_count`), `color` (the text), `color2` (the bars), `back` (the track of the bars) and `font`. `w` and `h` are the box of the whole list. See [Top programs](#top-programs-live).
- `spectrum`: the music spectrum, as a row, a column or a circle, with its own colours, the left or the right channel, or only the bass, the mids or the highs. See [The spectrum in a layout](#the-spectrum-in-a-layout).
- `image`: `file="C:\Pictures\logo.png"` (a path, or relative to the folder of the configuration file), `w`, `h` (the picture is fitted in), `opacity`. PNG, JPEG, GIF (first frame), BMP, WebP.
- A mistake is written on the screen with its line number (and in the console), and the rest of your settings keep working. The file is looked at again once a second, so what you save appears at once without a restart.

**The builder**: drag a box to move it, drag the corner to resize it (everything but a text; a text is sized with its *Text size*), click an element (or its entry in the list) to edit it on the right. Arrows nudge by half a percent, Delete removes, Ctrl+D copies, Ctrl+Z / Ctrl+Y undo and redo, and Alt while dragging turns the snapping off (positions snap to half a percent and to the edges and middle). *Lock* stops the mouse from moving an element (for a background rectangle). Every change is saved at once; *Add it to the screens* puts the layout in your `layout` list, and then the screen follows your work as you make it. To share a layout, give the `.layout` file to someone; they put it in their `layouts` folder.

The free layout is a screen like *tiles* or *frame*: it is shown when idle, and the gaming and music screens still take over when they start.

### Calendar and weather

Three elements for a free layout, and two screens that use them: **`layout = calendar`** (the month with today marked, the clock, the weather now and the next days) and **`layout = week`** (the weather now and a week of icons), each with a version for a portrait panel. The icons are drawn once from shapes (a sun with rays, soft clouds, drops, flakes, a bolt) and kept, so a frame costs a few small copies; the calendar is plain text.

```text
calendar x=2 y=6 w=32 h=88 font=smooth color=#EDEFF4 color2=#FF6B35 hot_color=#FF7A7A
weather  x=2 y=8 w=12 h=84
forecast x=33 y=7 w=64 h=86 shape=row days=7
forecast x=66 y=6 w=31 h=88 shape=column from=1 days=5 light=true
```

- `calendar`: the month of today, today in a disc (`color2`, orange by default), the holidays in `hot_color`, weekends a little dimmer; `color` is the colour of the numbers, `font` and `weight` as for a text. It always keeps room for six weeks, so it does not change size from a month to the next.
- `weather`: the icon of the weather now (`w`, `h` give the room, the icon is the biggest square in it). `color=` draws it all in one colour; `light=true` makes the clouds darker, for a light background.
- `forecast`: the next days with weekday, icon, high and low. `shape=row` puts a column for each day, `shape=column` a line for each day (with thin lines between, `color2`); `days` is how many (1-7), `from` the first one (`0` today, `1` tomorrow); `light`, `color` and `font` as above. The data is the 7-day forecast of the weather feature (it needs the weather to work: see [Weather](#weather)); the unit is `weather_unit`.
- More `{...}` for a text: `{weather_deg}` (`21°`; the smooth font draws the degree sign, the pixel font does not), `{weather_text}` (the conditions), `{weather_humidity}`, `{weather_high}`, `{weather_low}` (today), `{month}` and `{year}`.

**Holidays** are the main national ones of the country (fixed dates, those tied to Easter and "the n-th Monday of the month" kind), worked out in the program: no network and no file. Check your official calendar for regional days.

| Key | Values | Default |
|---|---|---|
| `calendar_country` | `auto`, `none`, or `IT` `US` `GB` `DE` `FR` `ES` `PT` `UA` `RU` | `auto` |
| `calendar_week_start` | `auto` (Sunday for the US, Monday elsewhere), `monday`, `sunday` | `auto` |
| `calendar_extra` | your own days, `MM-DD` separated by commas: `12-24, 08-15` | none |

`auto` takes the country of the place the weather is for, and without it the country that goes with the language of the screen (`en` has none: set `calendar_country`). The same calendar is the **`calendar` tile** of the tiles layout (`tiles = calendar, weather, clock | cpu, gpu, ram`), which also shows the new icons in its weather tile.

### Cozy scenes

A cozy scene is a picture of a place (a living room, a village, a tree house...) where the readings are part of the scenery, with a few small things that move. There are seven so far. **`layout = cozy-deep`** is a glass-dome house on the sea floor: the time and date are on the wall inside the dome, the CPU and GPU on two plates at its foot, the memory on a treasure chest, the network on the hull of a yellow submarine, and the weather and the next days in a panel; the fish swim and the bubbles rise when `cozy_fish` and `cozy_bubbles` are on. **`layout = cozy-lodge`** is a log lodge in the mountains under the northern lights: the time and date are on the wall, the CPU, GPU, memory and network on the planks of a signpost, and the weather and the next days in the corner; the snow falls, smoke rises from the chimney and the aurora sways when `cozy_snow`, `cozy_smoke` and `cozy_aurora` are on. **`layout = cozy-stilts`** is a house on stilts over a calm sea at sunset: the time and date are on the wall, the CPU, GPU and network on signs hung from the planks, the memory on a buoy, the weather and the next days in the sky, with a pier, a lantern and a boat; the sea ripples when `cozy_waves` is on. **`layout = cozy-city`** is a futuristic city at night: neon billboards on the towers carry the CPU, GPU, memory and network, the time is on the tall tower with the antenna, the weather and the next days are in a glass panel, and flying cars cross the sky when `cozy_traffic` is on. **`layout = cozy-treehouse`** is a tree house in a big tree at dusk: the time is on the clock inside, the CPU on a hanging sign, the GPU on a lantern, the memory on a crate and the network on a sign on a second tree, with the weather in the sky and a rope ladder; the fireflies glow and wander when `cozy_fireflies` is on. **`layout = cozy-village`** is a snowy Christmas village at night: the CPU, GPU, memory and network are on the signs of four little houses, the time is on the station tower, the weather and the next days are in the corner, and a little train runs along the track at the bottom (when `cozy_train` is on). **`layout = cozy-winter`** is a living room with a fireplace, a snowy window and a Christmas tree. The CPU is on the sign over the fire (and **the flames grow with the CPU load**), the GPU is on the lamp, the memory on the log basket, the weather is outside the window and the next days are on the board. There is a version for a portrait screen (three rooms, one over the other).

The scene is an ordinary free layout, so you can copy it in the layout editor and change it. The things that move are the **`cozy` element**, with `object=` one of:

```text
cozy x=37 y=54 w=11 h=29 object=fire
cozy x=17 y=11 w=15 h=57 object=snow count=40
cozy x=31 y=24 w=25 h=6 object=lights count=14
cozy x=10 y=11 w=4 h=15 object=smoke
cozy x=0 y=76 w=100 h=12 object=train count=3
cozy x=40 y=40 w=15 h=38 object=house count=3 color=#8A5A36 color2=#7A2E2E
cozy x=60 y=46 w=7 h=34 object=pine
```

- `fire`: five flames, logs and sparks, from the bottom of the box. `react=false` keeps the size still instead of following the CPU load; `color` and `color2` change the outer and the middle colour of the flames.
- `snow`: flakes falling through the box (`count` = how many, `0` = by the size; `color` = the flakes).
- `lights`: a string of bulbs in a gentle curve across the box that twinkle (`count` = bulbs).
- `smoke`: puffs rising from the bottom of the box, growing and fading (`count` = puffs, `0` = 5; `color`).
- `fireflies`: small warm dots that drift in the box and glow on and off (`count` = how many, `0` = by the size; `color`).
- `traffic`: small flying cars crossing the box in three lanes, some each way, at different speeds (`count` = how many, `0` = by the width; `color` = one colour for all, otherwise cyan, pink, amber and white).
- `waves`: rows of soft ripples on the sea, longer and faster near the bottom of the box, alternate rows going opposite ways (`count` = rows, `0` = by the height; `color`).
- `aurora`: northern lights, soft curtains green on one side and violet on the other, swaying and changing height (`count` = curtains, `0` = by the width; `color` and `color2` = the two ends).
- `bubbles`: bubbles rising through the box, swaying a little (`count` = how many, `0` = by the size; `color`).
- `fish`: small fish swimming across the box, some each way, with a little up and down (`count` = how many, `0` = by the width; `color` = one colour for all, otherwise orange, yellow, blue and pink).
- `train`: a little steam train with `count` cars (`0` = 3), running left to right along the bottom of the box and starting again; still, it stands parked in the middle. Put it over a track you draw.
- **Still scenery**, one element each however many shapes it is made of (so it costs one of the 200 elements of a layout, and nothing to draw twice): `pine` (`count` = tiers, `0` = 4; `color` the needles, `color2` the snow), `tree` (`color` the leaves, `color2` the lighter top), `house` (`count` = windows, `0` = 2; `color` the walls, `color2` the roof), `mountain` (`count` = layers, `0` = 14; `color` the rock, `color2` the snow), `cloud`, `lamp` (a lamp post, `color` the glow), `moon` (`color2` the sky behind it, which hides the bite) and `sun`. They never move and have no switch. In the visual builder they are under **Cozy scenery** next to the *Add* buttons.
- `anim=false` keeps that one object still, whatever the switches below say.

Nothing moves unless the options allow it, and a scene with nothing moving is a still picture drawn at the idle rate, the lightest there is. **Animation is for a few things only, and each one has its switch:**

| Key | Values | Default |
|---|---|---|
| `cozy_animation` | `true`/`false`: the master switch (false = every cozy scene is still) | `true` |
| `cozy_fire` | the flames move | `true` |
| `cozy_lights` | the string lights twinkle | `true` |
| `cozy_snow` | the snow falls | `false` |
| `cozy_smoke` | the smoke rises from the chimneys | `false` |
| `cozy_fireflies` | the fireflies glow and wander | `false` |
| `cozy_traffic` | the flying cars move | `false` |
| `cozy_waves` | the sea ripples | `false` |
| `cozy_aurora` | the northern lights sway | `false` |
| `cozy_bubbles` | the bubbles rise | `false` |
| `cozy_fish` | the fish swim | `false` |
| `cozy_train` | the little train runs | `false` |
| `cozy_reactive` | the fire follows the CPU load | `true` |
| `cozy_fps` | frames a second while something moves, `2`-`15` | `8` |

The scene is drawn in about 6 ms, so with the fire and the lights it costs about 8 frames a second of drawing, JPEG and USB; with `cozy_animation = false` it is drawn at the idle 2 frames a second. The editor has them in *Screens* > *Cozy scenes*, and the layout builder can add a *Cozy object* anywhere.

### The weather bar

A thin strip along the top or the bottom of the screen with the weather now (icon, temperature, conditions), the next days (weekday, icon, high and low), the date and the clock. It works on **tiles, deck, orbit, cards, console, blueprint, dots, lanes, pillars, frame, steam and the screens you designed**: the screen is drawn in the room that is left. It is off by default, it costs next to nothing (it is drawn again once a minute, when the clock changes) and it follows the weather of `weather_city` and `weather_unit`.

| Key | Values | Default |
|---|---|---|
| `weather_bar` | `off`, `top`, `bottom` | `off` |
| `weather_bar_clock` | `true`/`false`: the clock on the right | `true` |
| `weather_bar_date` | `true`/`false`: the date beside the clock | `true` |
| `weather_bar_days` | `0`-`6`: the next days | `3` |
| `weather_bar_opacity` | `0`-`100`: the background (`0` = see-through) | `60` |
| `weather_bar_text` | `white` or `black` (black goes with a light background) | `white` |
| `weather_bar_color` | the colour of the background (empty = dark for white text, white for black text) | none |
| `weather_bar_size` | `5`-`25`: height, % of the short side of the screen | `11` |
| `weather_bar_font` | `smooth` or `pixel` | `smooth` |
| `weather_bar_music` | `true`/`false`: also show the bar on the music layouts | `false` |
| `weather_bar_gaming` | `true`/`false`: also show the bar on the gaming layouts | `false` |

When the screen is too narrow, the bar drops what does not fit: first the conditions, then the days from the last, then the date. Every screen has its own config file, so each one can have its own bar. Music screens are full-panel cards and have no bar.

### The spectrum in a layout

A `spectrum` element draws the audio spectrum anywhere in a free layout, as many times as you like, each with its own look. Nothing changes until you add one. A layout that has a spectrum is drawn at the active frame rate while sound plays (and a still picture when it is silent), and the gaming and music screens still take over when they start.

```ini
# a row of bars across the bottom, mirrored: the low sounds in the middle
spectrum x=0 y=58 w=100 h=40 sym=true style=bars bars=80 gap=35 color=#00D4FF color2=#FF4FD8 flow=8
# a circle, left channel only
spectrum x=15 y=50 anchor=c w=24 h=92 shape=circle channel=left bars=48 inner=50 color=#00E0FF color2=#2A6BFF
# only the bass, as a column on the right
spectrum x=96 y=4 anchor=tr w=5 h=60 shape=column band=bass bars=16
```

| Key | Values | Default |
|---|---|---|
| `shape` | `row` (bars side by side), `column` (bars one above the other, growing to the right), `circle` (bars round a ring) | `row` |
| `style` | `bars`, `led` (separate segments), `peaks` (bars with a cap that falls slowly), `area` (a filled wave), `mirror` (growing both ways from a centre line) | `bars` |
| `channel` | `mix` (left + right), `left`, `right` | `mix` |
| `band` | `all`, `bass`, `mid`, `treble` (a third of the spectrum each, the bars of that third are stretched over the element) | `all` |
| `bars` | number of bars, `4`-`96` | `32` |
| `gap` | the space between bars, % of a bar, `0`-`80` | `25` |
| `sym` | `true` = mirrored: the low sounds in the middle of a row or column (at the start and the end of a circle), the high ones at the two ends | `false` |
| `flip` | `true` = grows the other way (down in a row, left in a column, inward in a circle) | `false` |
| `inner` | the hole of a circle, % of the radius, `0`-`95` | `40` |
| `rot` | where a circle starts, in degrees, `0`-`360` | `0` |
| `color` | the colour of the bars; without it the bars take the classic colours by level (green, yellow, red) | by level |
| `color2` | a second colour: the colour runs along the bars from `color` to `color2` | none |
| `flow` | seconds per loop of a gradient that travels along the bars (0 = still) | `0` |
| `hot`, `hot_color` | from that level (%) up, a bar takes `hot_color` | none |

Left and right on one screen: use two elements, one with `channel=left` and one with `channel=right` (the `stereo` design does it with two circles, and mirrors the second one). Bass, mid and treble: three elements with `band=` (the `bands` design). The left and the right channel are measured with the same reference, so the louder side really looks louder.

The look of the sound itself is set in the settings editor (*Screens*) or in the configuration, and applies live. It is the same for the spectrum of the standard screen and for the ones in your layouts:

| Key | CLI | Values | Default |
|---|---|---|---|
| `spectrum_gain` | `--spectrum-gain` | `-24` to `24` (dB): more or less sensitivity | `0` |
| `spectrum_compress` | `--spectrum-compress` | `0`-`100`: `0` = as measured, higher = the quiet parts rise and the loud ones are held down, so the bars stay full at a low volume | `0` |
| `spectrum_auto_gain` | `--spectrum-auto-gain` | `true`/`false`: `true` = the bars adapt to how loud the music is; `false` = a fixed reference, so the volume of your system decides how high they go | `true` |
| `audio_device` | `--audio-device` | empty = the default output; or a part of the name of the device to listen to | empty |

`audio_device` **needs a restart**. On Windows it is a part of the name of an output device (it is listened to as loopback: what that device plays) or of an input device (a microphone, line-in or a "Stereo Mix"); on Linux it is the name of a PulseAudio / PipeWire source (`pactl list short sources`). If nothing matches, the default output is used.

```ini
spectrum_gain = 6
spectrum_compress = 40
audio_device = Speakers
```

### Built-in designs

Thirty-three free layouts come with the program, so `layout = atelier` works with no file:

| Name | What it shows |
|---|---|
| `swiss` | a red block with a huge clock, big black figures on a light page |
| `dusk` | a sunset gradient, a giant light clock, bars whose colours flow *(animated)* |
| `aurora` | glass cards on a teal-to-violet gradient, bars that flow *(animated)* |
| `carbon` | matte black with amber lines, four columns, bars that flow *(animated)* |
| `eclipse` | three concentric rings that shimmer, the clock in the middle *(animated)* |
| `ledger` | a navy ledger with gold lines, one row per device, bars that flow *(animated)* |
| `haiku` | a huge light clock, lots of space, one line of readings |
| `peach` | a warm light page with three gradient rings |
| `winter` | a snowy night with a Christmas tree, fairy lights and gifts, the clock, the weather and three readings |
| `autumn` | a warm sunset with pumpkins and falling leaves |
| `spring` | a bright sky, green hills, clouds and daisies, on a light page |
| `summer` | a blue sky, a bright sun and the sea |
| `atelier` | ivory and champagne gold on charcoal: a light clock, hairlines, three fine rings |
| `noir` | white on black, one red hairline: a huge light clock and four quiet figures |
| `pearl` | cool and airy: the clock inside a fine ring, a ring on each side |
| `studio` | paper and ink: a light spec sheet, black figures, one orange accent |
| `mineral` | dark cards in sage green, a ring and six readings on each |
| `cluster` | a car instrument cluster: three big dials, the clock and the song on the side |
| `board` | an airport departure board: every number on a tile (pixel font) |
| `volt` | four loud colour blocks with giant figures |
| `blaze` | CPU in orange and GPU in magenta, giant figures |
| `halo` | two big rings (CPU, GPU), the clock in the middle, memory below |
| `gauges` | four dials: load and temperature of CPU and GPU |
| `terminal` | green-on-black readout, one line per device (CPU, GPU, RAM, network, disk) |
| `horizon` | a huge clock and three thin lines of load (CPU, GPU, RAM) |
| `ribbon` | clock, song and weather above a ribbon of readings |
| `pulse` | a mirrored row of 80 spectrum bars under the clock, the colour flows *(animated, with music)* |
| `radial` | a circular spectrum round the clock, with CPU and GPU on the sides *(animated, with music)* |
| `stereo` | two circles, the left channel in blue and the right one in pink, with the figures between them *(animated, with music)* |
| `bands` | three rows of bars: the bass in orange, the mids in magenta, the highs in cyan *(animated, with music)* |
| `pihole` | Pi-hole: a big ring with the share of blocked queries and the figures in a list |
| `pihole-cards` | Pi-hole: four cards (queries, blocked, share blocked, domains on the lists) |
| `pihole-ring` | Pi-hole: one big ring in the middle, queries and blocked on the sides *(animated)* |
| `pihole-console` | Pi-hole: a pixel-font readout, one line per figure |
| `pihole-minimal` | Pi-hole: the share blocked, huge and light |
| `pihole-light` | Pi-hole: a light page, figures in ink, one red accent |
| `pihole-flow` | Pi-hole: three wide bars with flowing colours (blocked, cache, forwarded) *(animated)* |

![dusk](img/layout-dusk-animated.gif)
![aurora](img/layout-aurora-animated.gif)
![carbon](img/layout-carbon-animated.gif)
![eclipse](img/layout-eclipse-animated.gif)
![ledger](img/layout-ledger-animated.gif)
![swiss](img/layout-swiss.png)
![haiku](img/layout-haiku.png)
![peach](img/layout-peach.png)
![atelier](img/layout-atelier.png)
![studio](img/layout-studio.png)
![noir](img/layout-noir.png)
![mineral](img/layout-mineral.png)
![cluster](img/layout-cluster.png)
![board](img/layout-board.png)
![pearl](img/layout-pearl.png)
![volt](img/layout-volt.png)
![blaze](img/layout-blaze.png)
![halo](img/layout-halo.png)
![gauges](img/layout-gauges.png)
![terminal](img/layout-terminal.png)
![horizon](img/layout-horizon.png)
![ribbon](img/layout-ribbon.png)
![pulse](img/layout-pulse-animated.gif)
![radial](img/layout-radial-animated.gif)
![stereo](img/layout-stereo-animated.gif)
![bands](img/layout-bands-animated.gif)
![pihole](img/layout-pihole.png)
![pihole-cards](img/layout-pihole-cards.png)
![pihole-ring](img/layout-pihole-ring-animated.gif)
![pihole-console](img/layout-pihole-console.png)
![pihole-minimal](img/layout-pihole-minimal.png)
![pihole-light](img/layout-pihole-light.png)
![pihole-flow](img/layout-pihole-flow-animated.gif)

On a portrait panel the program uses the version drawn for it. To change one, open the layout builder and pick **Copy a built-in design** (the copy is named as you typed in the name box, or `<design>-mine`); or save a file `layouts/atelier.layout` yourself: a file with the same name takes the place of the built-in one. The built-in designs are in the screens list of the settings editor, among the other layouts.

**Moving gradients.** A `bar` or `ring` can have a second colour, `color2=#RRGGBB`: the filled part then runs from `color` to `color2` (a straight run, whatever the value). With `flow=<seconds>` the gradient also flows along the bar or round the ring, one loop in that many seconds (`flow=0` or no `flow`: still). A bar over its `hot` value takes the hot colour as before. `dusk`, `aurora`, `carbon`, `eclipse` and `ledger` use it, and so do the spectrums of `pulse`, `radial`, `stereo` and `bands`. The classic screens can do it too, see [Flowing colours on the classic screens](#flowing-colours-on-the-classic-screens). In the layout builder: *Gradient to* (the second colour) and *Flow* under the bar or ring. While a screen with a flowing gradient is on, the program draws about 20 frames a second (and nothing more when there is none).

**Font of a text.** In a free layout every `text` and `ring` can say `font=smooth` (the thin anti-aliased Poppins) or `font=pixel`, and with the smooth font `weight=light`, `regular` or `medium`. Without them the text uses the font of the configuration (`font = ...`). This is how `atelier` and the others get their light, elegant figures whatever the global font is. The layout builder has the same choices under *Font*.

## Preset layouts

| Key | CLI | Values | Default |
|---|---|---|---|
| `layout` | `--layout` | one or more names, comma-separated, each optionally `name:seconds` | none (standard screen) |
| `layout_interval` | `--layout-interval` | `2`-`3600` | `15` |
| `layout_spectrum` | `--layout-spectrum` | `true`/`false` | `false` |
| `bar_animation` | `--bar-animation` | `true`/`false` | `true` |
| `layout_hold_on_music` | `--layout-hold-on-music` | `true`/`false` | `false` |

Names (`trofeo_lcd.exe --layout list` prints these with descriptions):
`default, default2, cpu-gpu, temps, overview, grid6, clock-center, io, music,
gaming, cpu, gpu, tiles, deck, cards, orbit, console, steam, frame, weather, news`.

- `default` = the standard screen (status lines, spectrum, big clock).
- `default2` = the standard screen with [per-item](#per-item-control) styling.
- `news` = the [ticker](#ticker)'s headlines, big and scrolling, full screen.
- `tiles` = the [glass tiles](#tiles-layout) dashboard.
- `steam` = the [Steam cover flow](#steam-cover-flow-applies-live): your installed Steam games as covers in perspective.
- `frame` = the [digital picture frame](#digital-frame): a collage of the pictures of a folder.
- Everything else replaces the clock with big panel(s); the top status block
  and spectrum turn off (use `show = nowplaying, time` etc. to add lines back
  on top of a panel layout; the game dashboard stays on regardless — turn it
  off with `hide = dashboard`). Set `layout_spectrum = true` to keep the audio
  spectrum visible on top of a panel layout while music is playing.

**Moving gradients** (`bar_animation`): the free layouts that have a flowing gradient on their bars or rings (`dusk`, `aurora`, `carbon`, `eclipse`, `ledger`, and your own with `flow=`) move; `bar_animation = false` keeps every gradient still, and then the screen is drawn at the usual idle rate. It switches off the flow on the classic screens too (`dash_flow`, `tiles_flow`). Applies live when the file is saved.

**Staying put while music plays**: with `layout_hold_on_music = true` the
rotation freezes on the *first* layout of the list as soon as music starts
(put the screen you want with the spectrum first, e.g. `layout = default,
weather, cpu-gpu`), instead of the spectrum covering whichever panel happened
to be up. When the music stops the rotation starts again from the first
layout.

**Rotation**: list several layouts to cycle through them. By default each
gets `layout_interval` seconds; give any entry its own duration with
`name:seconds` (2-3600) and it keeps that duration regardless of the others:

```ini
# Every layout gets 15s (layout_interval default):
layout = cpu-gpu, temps, music

# The standard screen for 30s straight, then the weather panel for just 5s,
# then back to 30s of the standard screen — not alternating every 5s:
layout = default:30, weather:5

# Mixing: cpu-gpu gets its own 20s, gpu falls back to layout_interval (40s here):
layout = cpu-gpu:20, gpu
layout_interval = 40
```

```ini
# Rotate the classic screen with the custom per-item one:
layout = default, default2
layout_interval = 20
```

## Tiles layout

`layout = tiles` shows rounded, semi-transparent tiles. Every key can also be a command-line flag
(`tiles_font` → `--tiles-font`), and all of them are applied live.

| Key | Values | Default |
|---|---|---|
| `tiles` | the tiles: `clock cpu cpu_temp cpu_watt gpu gpu_temp gpu_hotspot gpu_watt ram net disk fps weather music pihole calendar`, and with LibreHardwareMonitor `cpu_fan case_fan pump gpu_fan fans mb_temp disk_temp`, `,` between tiles, `\|` between rows, `:ring` for a ring, `clock:tall` (first tile only) as tall as all the rows; at most 16 | `clock:tall, cpu_temp, gpu_temp \| ram:ring, cpu:ring, gpu:ring` |
| `tiles_rpm` | a `CPU 1240 / CASE 780 RPM` line on the CPU tiles (needs LibreHardwareMonitor) | `true` |
| `tiles_fan_max` | the RPM that fills the bar of a fan tile, `500`-`10000` | `2500` |
| `tiles_font` | `smooth` \| `pixel` | `smooth` |
| `tiles_theme` | `dark` \| `light` | `dark` |
| `tiles_color` | the fill of the tiles | by theme |
| `tiles_text_color` | the text | by theme |
| `tiles_opacity` | `0`-`100` | by theme (66 / 52) |
| `tiles_radius` | corner radius, `0`-`80` | automatic |
| `tiles_gap` | space between tiles, `0`-`60` | `14` |
| `tiles_clock_seconds` | `true`/`false` | `false` |
| `tiles_cpu_watt_max`, `tiles_gpu_watt_max` | what 100% of the watt bar is, `10`-`2000` | `200`, `400` |
| `tiles_fps_max` | what 100% of the FPS bar is, `30`-`1000` | `240` |
| `tiles_flow` | colours that flow on the bars and rings, seconds per loop, `0`-`60` ([details](#flowing-colours-on-the-classic-screens)) | `0` |
| `tiles_bar_color` | `auto` (green-yellow-red by level), a color, or several (a gradient) | `auto` |
| `tile_<name>_color` | the same, for one tile (`tile_gpu_color`, `tile_cpu_temp_color`, ...) | `auto` |
| `tiles_bg` | `global` \| `color` \| `gradient` \| `effect` \| `image` | `global` |
| `tiles_bg_color` | one color, or several for a gradient | |
| `tiles_bg_image` | a picture, for `tiles_bg = image` | |
| `tiles_bg_dim` | darkens the picture / effect, `0`-`100` | `0` |
| `tiles_palette` | **a color of its own for every tile**, from the color presets: names separated by commas (`pastel fluo neon candy sunset ocean aurora fire forest ice mono rainbow` plus the one-color and water presets), `all`, `custom`; `off`/empty = one color for all | off |
| `tiles_colors` | your own colors (two or more), for `custom` | |
| `tiles_palette_interval` | seconds a preset stays before the next fades in, `5`-`3600` | `20` |
| `tiles_palette_stagger` | `0` = every tile changes preset at the same moment ... `100` = spread over the whole interval | `50` |

With `tiles_palette` the colors of the tiles drift slowly along the preset (a lap in 90 s) and,
with several presets, fade from one to the next. They are blended into the tile fill and kept dark
enough for the text (pale enough in the light theme). The screen asks for 5 frames a second.

```ini
layout = tiles
tiles_palette = pastel, ocean, sunset
tiles_palette_interval = 30
tiles_palette_stagger = 70
# one single preset: only the slow drift
# tiles_palette = aurora
# your own colors
# tiles_palette = custom
# tiles_colors = #FF0080, #00C8FF, #FFC800
```

## Fans and sensors (LibreHardwareMonitor)

*Which reading needs what?* AMD Ryzen CPU temperature and power are read by the program itself (Windows: PawnIO
and Administrator; Linux: `k10temp` and RAPL). **Intel CPUs have no built-in reader**: on Windows their
temperature and power come from LibreHardwareMonitor, on Linux they stay empty. NVIDIA and Radeon cards are read
through their drivers. The full table and the set-up steps are in the docs,
[Which sensors you need and what to install](docs/SENSORS.md).

Fan speeds come from [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)'s
web server: start it **as administrator**, then *Options → Remote Web Server → Run* (port 8085) and
leave it open. Nothing happens when it is not running. All of these apply live (a new address or
interval is picked up within a few seconds); every key can also be a command-line flag
(`lhm_cpu_fan` → `--lhm-cpu-fan`).

| Key | Values | Default |
|---|---|---|
| `lhm` | `true` \| `false` | `true` |
| `lhm_url` | the address of the web server | `http://127.0.0.1:8085` |
| `lhm_interval` | seconds between readings, `1`-`60` | `2` |
| `lhm_cpu_fan` | a part of the name of the CPU fan sensor (empty = automatic) | automatic |
| `lhm_case_fan` | the same, for the case fans (the average of the ones that spin) | automatic |
| `lhm_pump` | the same, for the pump / AIO | automatic |
| `lhm_mb_temp` | the same, for the motherboard temperature | automatic |

The automatic choice: the CPU fan is a fan whose name contains "cpu" (and is not a pump); the pump
one whose name contains "pump"; the case fans are the other fans of the board (the average of the ones
that spin; fans at 0 RPM are not plugged in); the GPU fan the one of the graphics card; the motherboard
temperature the one called motherboard / system / board; the disk temperature the hottest drive. Names are
matched on a part of "device / sensor", any case. `trofeo_lcd --lhm-list` prints what LibreHardwareMonitor
reports and what each role picked, so you can see which name to write. A value with a `#` in it goes in
quotes: `lhm_cpu_fan = "Fan #2"`.

Where the readings show up: the `cpu_fan`, `case_fan`, `pump`, `gpu_fan`, `fans`, `mb_temp` and
`disk_temp` [tiles](#tiles-layout), the `tiles_rpm` line on the CPU tiles, the CPU line of the status
screens (`hide = cpu_fan, case_fan, pump`), [Deck, Cards, Orbit and Console](#deck-cards-orbit-and-console), and the
[DeepCool display](#deepcool-integration-restart-required). The GPU fan fills in when the driver does
not report one, and the CPU temperature and power when the built-in sensor does not know the CPU.

```ini
lhm_cpu_fan = "Fan #2"
lhm_pump = AIO
tiles = clock:tall, cpu_temp, fans | ram:ring, cpu:ring, cpu_fan:ring, mb_temp
```

## GPU usage source

On a Radeon card the Windows "GPU Engine" counter (the Task Manager's source) only sees the 3D engine
and can read far lower than the Radeon software (about 60 % where the overlay says 100 %). So, by default,
the usage shown in the tiles, status lines and layouts is the **driver's own figure** when it gives one;
otherwise (NVIDIA cards, Linux, drivers that do not report it) the Windows counter is used as before.
Applies live.

| Key | Values | Default |
|---|---|---|
| `gpu_usage_source` | `auto` (the Radeon driver's figure, else the Windows counter) \| `windows` (always the Windows counter) | `auto` |

`trofeo_lcd --diag` prints the driver's figure (`activity`), the Windows counter and the engines that are busy,
to compare them.

## New version notice *(restart required)*

When switched on, the program looks on GitHub **once at start-up** (one HTTPS request, nothing is sent about
your computer, nothing is downloaded) and, if the latest release is newer than the running version, draws a
banner at the bottom of the screen, over everything else, for a few seconds. No network or no answer: nothing
happens. In the editor: *System → New version notice*.

| Key | Values | Default |
|---|---|---|
| `update_check` | `true` \| `false`: look for a new version | `false` |
| `update_notice_secs` | how long the banner stays, `2`-`120` seconds | `8` |
| `update_check_hours` | check again every N hours; `0` = only at start-up; max `720` | `0` |

`trofeo_lcd --update-demo` shows the banner at once with a made-up version, to see how it looks (it works even
with `update_check = false`).

## Deck, Cards, Orbit and Console

Four more full screens (`layout = deck`, `cards`, `orbit`, `console`), and four quiet ones below ([Blueprint, Dots, Lanes and Pillars](#blueprint-dots-lanes-and-pillars)) that share the same panels and the same `dash_*` look. On a portrait panel (`orientation = portrait`) they stack their parts in a column: one row per device in `deck` and `orbit`, one card under the other in `cards` (the `|` groups are read in order), one tile under the other in `console`. Every key can also be a command-line
flag and all of them apply live. Panels: `cpu gpu ram fans net disk clock weather music fps pihole drives top_cpu top_ram` (`clock` also shows
the weather and the playing track; `drives` has one bar per drive letter, filled to how much of it is used; `top_cpu` and `top_ram` list the programs that use the most, see [Top programs](#top-programs-live)). `fans` needs [LibreHardwareMonitor](#fans-and-sensors-librehardwaremonitor).

![The fps panel in deck, cards, orbit and console](img/dash-fps.png)

| Key | Values | Default |
|---|---|---|
| `deck` | 2 to 5 panels, one per column | `cpu, gpu, ram, clock` |
| `deck_gauge` | the gauge line on top of each column | `true` |
| `cards` | `\|` between columns, `,` stacks cards in a column; up to 6 columns of 3 cards | `clock \| cpu \| gpu \| ram, disk \| music, net` |
| `cards_radius` | corner radius, `0`-`60` | by size |
| `cards_gap` | pixels between cards, `0`-`40` | `12` |
| `cards_history_contrast` | how visible the history graph behind each card is, `0` (hidden)-`400` % | `100` |
| `orbit` | 1 to 4 devices, one cluster of rings each | `cpu, gpu, ram` |
| `orbit_clock` | the clock block on the right | `true` |
| `orbit_legend` | the names of the rings under each cluster | `true` |
| `console` | 1 to 7 tiles in a row | `cpu, gpu, ram, net, disk` |
| `console_focus` | which tile is in focus (bigger, lit, with graph and readings): `rotate` (they take turns) \| `load` (the busiest of CPU, GPU, RAM, network and disk; it moves only when another one is ahead by 10 points for 3 seconds) \| `none` (no focus, all tiles detailed and equal) \| the name of a tile (`cpu`, `gpu`, `ram`, `net`, `disk`, `clock`, `pihole`, `drives`, ...): that one is always in focus (the first of its kind; no focus if it is not in the row) | `rotate` |
| `console_interval` | seconds each tile stays in focus with `rotate`, `2`-`120` | `6` |
| `console_bar` | the bar on top with the names of the tiles (the one in focus underlined) and the clock | `true` |
| `dash_palette` | `default` or a preset of the animated backgrounds (`pastel`, `ocean`, `sunset`, `midnight`, `dusk`, `mint`, ...) | `default` |
| `dash_colors` | your own accent colors (used instead of the preset) | |
| `dash_hero` | the big number of the CPU and GPU: `temp` (temperature) \| `load` (usage); the other one becomes a small reading and the graph follows | `temp` |
| `cards_fan` | the fan RPM at the top right of the CPU and GPU cards (needs [LibreHardwareMonitor](#fans-and-sensors-librehardwaremonitor)) | `true` |
| `cards_cpu_threads` | one bar per logical processor next to the CPU value, with "N cores · M threads" below | `false` |
| `dash_font` | `smooth` \| `pixel` | `smooth` |
| `dash_theme` | `dark` \| `light` (a white plate, dark text and pastel cards) | `dark` |
| `dash_text_color` | the text | by theme (white / dark blue) |
| `dash_plate_color` | the colour of the panel behind the screen (all layouts but `cards`) | by theme (near black / white) |
| `dash_plate` | opacity of that panel, `0`-`100` (`0` = no panel) | `50` dark, `92` light |
| `cards_opacity` | opacity of the cards, `0`-`100` | `100` |
| `dash_flow` | colours that flow on the rings, the gauge, the bar and the cards, seconds per loop, `0`-`60` ([details](#flowing-colours-on-the-classic-screens)) | `0` |
| `dash_graph` | the graphs of the last minutes | `true` |
| `dash_history` | seconds of history, `20`-`600` | `90` |
| `dash_net_max` | network MB/s that fills a ring or gauge, `1`-`1000` | `25` |
| `dash_bg` | `global` \| `color` \| `gradient` \| `effect` \| `image` | `global` |
| `dash_bg_color` / `dash_bg_image` / `dash_bg_dim` | for `color`/`gradient`, for `image`, darkening `0`-`100` | |

The accent colours of `console` go one per tile, in order, so `dash_palette` / `dash_colors` / `dash_theme` are its
colour themes (`dash_theme = light` gives white tiles with a pastel focus). In portrait the tiles are stacked in a column (the one in focus is the tall one) and the bar shows only the date and the clock. The focus changes at the pace of the
screen redraw (about once a second). The maxima of watts and fan speed are the ones of the tiles (`tiles_cpu_watt_max`, `tiles_gpu_watt_max`,
`tiles_fan_max`) and the seconds on the clock `tiles_clock_seconds`. The rings of `orbit` are: CPU load /
temperature / power, GPU load / temperature / power, RAM / disk / network, one per fan for `fans`. Each cluster
takes its own run of colors from the palette. A reading that does not exist (no temperature sensor, no
LibreHardwareMonitor) is left out and the rest rearranges itself. The screen is redrawn about once a second and
only when something changed; `dash_bg = effect` or `image` asks for the frame rate of that background.

```ini
layout = cards
cards = clock | cpu, ram | gpu, fans | net, disk, music
dash_palette = ocean
cards_gap = 16
```

Background control. `dash_theme = light` gives a white panel with dark text (and pastel cards); `dash_plate_color`
and `dash_plate` set the colour and the opacity of the panel behind the screen (every layout of the family except `cards`), and `cards_opacity` the one of
the cards, so that an animated background (`background_effect`, or `dash_bg = effect`) shows through:

```ini
layout = orbit
background_effect = aurora
dash_theme = light
dash_plate = 35            # see the aurora through a white veil
# dash_plate_color = #FFF4E0   # or any other colour of panel
# layout = cards
# cards_opacity = 45
```
When the cards are see-through (below 65 on the dark theme) their text turns white, since what is behind them is the dark background.


## Top programs (live)

Which program is eating the processor, or the memory, right now? Three ways to show it:

- the panels **`top_cpu`** and **`top_ram`**, listed like any other panel of `deck`, `cards`, `orbit`, `console`, `blueprint`, `dots`, `lanes` and `pillars` (`cards = cpu | top_cpu | top_ram | gpu`, `orbit = cpu, top_cpu, top_ram`). Where there is room they draw up to five rows with a bar under each name; where there is not (the rings of `orbit`, a narrow lane) the first program is the big text and the others are small readings;
- the **`procs`** element of a free layout and of the visual builder (*Top programs*), with its own size, colours and font: `procs x=54 y=22 w=42 h=66 sort=ram count=5 color2=#FF6FA8`;
- the screen **`layout = processes`** (also for a portrait screen): the clock and the two lists.

![The programs that use the most, in the cards](img/dash-top.png)

The processes are read by a thread of its own (`top-procs` in the `perf_log`), every `top_interval` seconds and only while a screen shows one of the lists; when none does, nothing is read. The processes of the same name are added up (a browser is dozens of them), and the idle process is never listed. Memory is what the process holds in RAM now (the working set on Windows, which can differ a little from the figure the Task Manager shows). CPU is a change between two readings, so the first list after the screen starts to show it is empty for a second or so.

| Key | What it does | Default |
|---|---|---|
| `top_count` | how many programs, 1-10 (the panels draw up to 5, the `procs` element up to 10) | `5` |
| `top_interval` | seconds between two readings, 1-30 | `2` |
| `top_group` | `true`/`false`: add the processes of the same name up | `true` |
| `top_exclude` | names left out, separated by commas, with or without `.exe` (`MsMpEng, Memory Compression`) | empty |
| `top_cpu_of` | `pc`: the CPU in % of the whole processor, like the Task Manager; `core`: in % of one core (it can pass 100) | `pc` |
| `top_hide_names` | `true`/`false`: show `PROGRAM 1`, `PROGRAM 2` ... instead of the names, for a screen that is shown on video | `false` |

All of them apply live, and are in the editor under *Deck, Cards, Orbit and Console*.

## Blueprint, Dots, Lanes and Pillars

Four quiet screens of the same family as [Deck, Cards, Orbit and Console](#deck-cards-orbit-and-console): `layout = blueprint`, `dots`, `lanes`, `pillars`. They show the same panels (`cpu gpu ram fans net disk clock weather music fps pihole drives top_cpu top_ram`), take their colours, theme, font, history and background from the same `dash_*` keys (`dash_theme`, `dash_palette`, `dash_colors`, `dash_history`, `dash_plate`, `dash_flow`, ...) and stack their parts in a column on a portrait panel. Every key can also be a command-line flag and all of them apply live. In the settings editor they are in the *Deck, Cards, Orbit and Console* section.

So each of them comes in a black and in a white version: `dash_theme = dark` (black plate, white text) or `light` (white plate, dark text), with any of the colour presets (`dash_palette = ocean`, `sunset`, `mint`, ...) or your own colours (`dash_colors`), and a background of its own (`dash_bg = color | gradient | effect | image`). For a pure black or pure white screen use `dash_bg = color` with `dash_bg_color = #000000` or `#FFFFFF`.

| Layout | What it looks like |
|---|---|
| `blueprint` | A technical drawing: every panel has four corner marks, a faint dot grid, a ruled header with its number, a big light value, a thin line graph with a scale (`-90S` ... `NOW`) and the readings joined to their values by dotted leaders. |
| `dots` | A dot matrix: a big light value and, under it, the history as a histogram made of dots (the newest column is lit brighter). Panels without a history get a row of dots filled to the value. |
| `lanes` | One lane per device, one under the other: the name and the value on the left, a graph across the middle, up to three readings on the right. |
| `pillars` | A tall capsule per device that fills to its load, with scale marks beside it, and the value, a small graph and the readings next to it. |

| Key | Values | Default |
|---|---|---|
| `blueprint` | 1 to 5 panels, side by side | `cpu, gpu, ram, net` |
| `blueprint_frame` | `corners` (four marks) \| `box` (a thin box) \| `none` | `corners` |
| `blueprint_grid` | the faint dot grid | `true` |
| `blueprint_ticks` | the scale under the graph | `true` |
| `dots` | 1 to 5 panels, side by side | `cpu, gpu, ram, clock` |
| `dots_rows` | rows of dots of the histogram, `3`-`16` | `8` |
| `dots_shape` | `round` \| `square` | `round` |
| `dots_size` | how much of its space a dot fills, `30`-`100` % | `70` |
| `lanes` | 1 to 5 lanes, one under the other | `cpu, gpu, ram, net` |
| `lanes_graph` | `area` \| `line` \| `bars` | `area` |
| `lanes_stats` | the readings on the right | `true` |
| `lanes_divider` | a line between the lanes | `true` |
| `pillars` | 1 to 5 panels, side by side | `cpu, gpu, ram, net` |
| `pillars_width` | thickness of the capsule, `8`-`60` % of the width of its panel | `24` |
| `pillars_ticks` | the marks of the scale beside the capsule | `true` |
| `pillars_graph` | the graph beside the value | `true` |

```ini
layout = lanes
lanes = cpu, gpu, ram, net, disk
lanes_graph = bars
dash_palette = ocean
```

## Flowing colours on the classic screens

The bars of the classic screens can have a gradient that travels, like the animated designs. It is off until you give it a number of seconds per loop, and `bar_animation = false` (see [Preset layouts](#preset-layouts)) keeps it off whatever you set. Both keys apply live.

| Key | Values | Default |
|---|---|---|
| `dash_flow` | seconds per loop for `orbit` (the rings), `deck` (the gauge on top of each column), `console` (the bar on top) and `cards` (the gradient of the cards), `0`-`60` | `0` (still) |
| `tiles_flow` | seconds per loop for the bars and the rings of `tiles`, `0`-`60` | `0` (still) |

```ini
layout = orbit
dash_flow = 6      # one loop every 6 seconds
```

While such a screen is on, the program draws at least 20 frames a second; with the keys at `0` nothing changes.

## Digital frame

`layout = frame`: a collage of the pictures of a folder, with the glass tiles of the
[tiles layout](#tiles-layout) at the sides. Every key can also be a command-line flag
(`frame_folder` → `--frame-folder`), and all of them are applied live.

| Key | Values | Default |
|---|---|---|
| `frame_folder` | the folder with the pictures (JPG, PNG, WebP, BMP, GIF; not HEIC) | none: the screen asks for it |
| `frame_style` | `mosaic` (a tidy collage) \| `polaroid` (scattered prints with a white border) | `mosaic` |
| `frame_photos` | pictures on screen at once, `1`-`9` (never more than the folder has) | `5` |
| `frame_interval` | seconds between changes: each time ONE picture is replaced, `2`-`3600` | `8` |
| `frame_order` | `shuffle` (every picture comes up before any repeats) \| `name` (alphabetical, round and round) | `shuffle` |
| `frame_transition` | `fade` \| `slide` (a wipe in the mosaic, a print dropping in with polaroid) | `fade` |
| `frame_recursive` | include the subfolders | `false` |
| `frame_refresh` | seconds between two looks at the folder, `5`-`3600` | `60` |
| `frame_bg` | `blur` (the current picture, blurred and dark) \| `dark` \| `global` (the program's normal background, image or effect) | `blur` |
| `frame_dim` | how dark the blurred background is, `0`-`100` | `60` |
| `frame_gap` | mosaic: pixels between the pictures, `0`-`40` | `10` |
| `frame_radius` | mosaic: corner radius, `0`-`60` | `14` |
| `frame_left`, `frame_right` | the tiles of the side columns (names as in `tiles`, `:ring` allowed, `none` = no tiles: that side goes to the pictures) | `clock, ram:ring` / `cpu:ring, gpu:ring` |
| `frame_side_width` | width of a side in % of the long side of the screen, `8`-`35` | `17` |

- On a **portrait** screen the sides become a strip at the top (`frame_left`) and one at the
  bottom (`frame_right`).
- The look of the sides (theme, font, colors, `tiles_palette`, ...) is the one of the
  [tiles layout](#tiles-layout).
- Phone photos are shown upright (the EXIF rotation is applied). With fewer pictures than
  `frame_photos` the collage has as many places as pictures and nothing changes.
- A folder that is missing or has no pictures shows a message; files that cannot be read are
  skipped. In the settings editor, the *Digital frame* section has a folder picker and a preview
  with your own pictures.
- Cost: the pictures are decoded and scaled on a background thread, once per change; while nothing
  moves the screen idles at 2 frames a second, and a change runs at 20 for about a second and a
  half.

```ini
layout = frame
frame_folder = C:\Users\Me\Pictures\Holidays
frame_style = polaroid
frame_photos = 4
frame_interval = 12
frame_transition = slide
frame_left = clock
frame_right = cpu:ring, gpu:ring, ram:ring
tiles_theme = dark
tiles_palette = ocean, sunset      # the side tiles in changing colors
```

## The gaming screens *(applies live)*

What is shown while a game runs (see [the automatic gaming screen](#the-automatic-gaming-screen-applies-live) for when it switches). All keys are in the settings editor, section "Gaming screen", and can also be given on the command line (`--gaming-layout neon`).

| Key | Values | Default |
|---|---|---|
| `gaming_layout` | `classic` (the big squares), `arena`, `zen`, `cockpit`, `tactical`, `neon`, `telemetry`, `quest`, `arcade` | `arena` |
| `gaming_items` | 1-4 of `cpu, gpu, ram, fans, net, disk` (the first gets the most room) | `gpu, cpu, ram` |
| `gaming_hero` | `load` / `temp`: the big number of CPU and GPU | `load` |
| `gaming_graph` / `gaming_history` | the FPS graph (designs that have one) / seconds of history `20`-`600` | `true` / `60` |
| `gaming_fps_max` | `30`-`1000`: FPS at the end of the gauges (your monitor's refresh rate) | `144` |
| `gaming_warn_temp` | `50`-`110` °C from which a reading turns red | `80` |
| `gaming_glow` | `0`-`100`: glow around numbers and lines | `60` |
| `gaming_info` | `true` / `false`: the name of the game and its facts | `true` |
| `gaming_details` | any of `session, total, resolution, memory, store` (`none` = no facts) | `session, total, resolution` |
| `gaming_cover` | `true` / `false`: the Steam cover where the design has room | `true` |
| `gaming_clock` | `true` / `false` | `true` |
| `gaming_palette` / `gaming_colors` | `default` or a preset of `dash_palette` / your own colors, e.g. `#FF2BD6, #00E5FF` | the design's colors |
| `gaming_font` / `gaming_text_color` | `auto` (the design's: pixel for arcade), `smooth`, `pixel` / a color | `auto` / by design |
| `gaming_bg` | `design` (the gradient of the design), `global`, `color`, `gradient`, `effect`, `image` | `design` |
| `gaming_bg_color`, `gaming_bg_image`, `gaming_bg_dim` | colors for `color`/`gradient`, a picture for `image`, darken `0`-`100` | none, none, `0` |

**Finding the game.** The program looks at the program in the foreground twice a second. The name is taken from your Steam library when the program is inside a Steam game's folder, from the install folder for the Epic Games, GOG and Xbox stores, otherwise from the window title, otherwise from the name of the program. It keeps the game while another window is in front for a moment (the game is only replaced when the new foreground program is drawing frames, or the game has closed). Facts: `session` is the time since the game was first seen, `total` the hours played from Steam's own record (when Steam has it), `resolution` the size of the game window, `memory` the RAM the game uses, `store` Steam / Epic / GOG / Xbox. Without Steam the name is a best guess from the window title. The FPS needs the program to run as Administrator (see [In-game FPS dashboard](#in-game-fps-dashboard-restart-required)); without it the screens show a hint instead of the number.

```ini
gaming_layout = neon
gaming_items = gpu, cpu, ram, fans
gaming_details = session, total, memory
gaming_fps_max = 165
gaming_bg = effect          # with background_effect = aurora, for example
```

## Steam cover flow *(applies live)*

`layout = steam` shows the installed Steam games as covers in a perspective row with a reflection. Only local files are read (Steam's `libraryfolders.vdf`, the `appmanifest` files, the cover pictures Steam has cached in `appcache/librarycache` and, when there, the play times in `userdata`): no account and no internet. Games Steam has not cached a cover for get a generated card; tools and redistributables (Steamworks, Proton, runtimes) are left out.

| Key | Values | Default |
|---|---|---|
| `steam_path` | Steam's folder; empty = found by itself (the registry on Windows, then the usual folders) | empty |
| `steam_order` | `recent` (last played first), `name`, `random` | `recent` |
| `steam_only_covers` | `true`: skip the games without a cached cover | `false` |
| `steam_interval` | `2`-`600` seconds the row rests on each game | `6` |
| `steam_speed` | `100`-`5000` milliseconds the slide takes | `800` |
| `steam_side` | `1`-`5` covers on each side of the middle one | `3` |
| `steam_tilt` | `0`-`90` degrees the side covers lean | `55` |
| `steam_reflection` | `0`-`100` (`0` = none) | `45` |
| `steam_title` / `steam_details` / `steam_clock` | the name of the game / hours played and last time / the clock | `true` |
| `steam_bg` | `blur` (the middle cover, blurred), `global`, `color`, `gradient`, `effect`, `image` | `blur` |
| `steam_bg_color`, `steam_bg_image`, `steam_bg_dim` | colors, a picture, darken `0`-`100` | none, none, `0` |

With `steam_bg = global` the program's own background shows through — a picture, a video or an animated effect (`background_effect = aurora`). The row is redrawn only while it slides (a few times a second when it rests, more with an animated background). Covers are read one per frame and kept, so the first lap may show a card for a moment.

```ini
layout = default:30, steam:20
steam_interval = 8
steam_tilt = 70
steam_bg = global
background_effect = aurora
```

## Screenshot hotkey — command-line only *(restart required)*

| CLI | Values | Default |
|---|---|---|
| `-k`, `--screenshot-key <KEY>` | `f1`-`f12`, `printscreen` | disabled |

No `trofeo.conf` key for this one either — global hotkey (works even without
focus) that saves the current LCD frame as a lossless PNG to the Desktop.

```
trofeo_lcd.exe --screenshot-key f9
```

## Hide the console window — command-line only *(restart required)*

| CLI | Values | Default |
|---|---|---|
| `--hide-console` (flag, no value) | — | disabled |

Hides the terminal window right after startup (Windows only); no `trofeo.conf`
key for it. No log file is written in its place — if something goes wrong,
check `trofeo-errors.txt` next to the executable for config problems, since
nothing else prints anywhere visible.

```
trofeo_lcd.exe --hide-console
```

## Share your design

The settings editor has a page of its own, **Share your design** (last in the list), to show your screen in the project's gallery on GitHub. It has no setting in `trofeo.conf`.

1. Press **Take a picture of my screen**. The editor asks the running `trofeo_lcd` (it must be running with the same configuration file, version 2.17 or newer) to save the picture it is showing; within a second the picture appears in the editor. The files go to a `gallery` folder next to `trofeo.conf`. **Use the preview instead** makes the picture from the editor's preview, which uses made-up values.
2. **Look at the picture.** It is public once posted: the title of the song playing, the name of a game, the city of the weather or other names may be on it.
3. **Copy the settings** copies the settings of the look that you set (screens, colors, fonts, tiles, music design...). Files, folders, the weather city, the sensors and the system settings are never included. The **background picture** is not in the text: it travels as a file, with **Save my look as a theme file to attach** (it writes `name.theme.txt` and, if you use a still picture as background, `name.background.jpg`; see [the background of a theme](#your-own-themes--save-export-share-import)).
4. **Open the GitHub page**: the gallery form of the project. Drag the picture file into the box for it, paste the settings, and send. You need a GitHub account; the program does not send anything by itself and keeps no token.

**Import a design** goes the other way: paste the settings of a gallery post and press *Import*; the settings of the look are applied to your file (not saved until you press Save), the others are listed and left out.

The gallery is the list of issues with the label `gallery`: <https://github.com/haven80/trofeo-lcd-rs/issues?q=is%3Aissue+label%3Agallery>. Behind the button, the editor writes a small file `trofeo_share.request` next to the configuration file and the program, which looks for it twice a second, saves the picture and removes it.

## Start minimised in the tray *(restart required, Windows)*

| Key | CLI | Values | Default |
|---|---|---|---|
| `start_in_tray` | `--start-in-tray` | `true`/`false` | `false` |

With `start_in_tray = true` (settings editor: *System*, "Start minimised in the tray"), once the program is
running — the screen is found and working — its console window goes away and an **icon appears in the notification
area** of the taskbar. A click on the icon shows or hides the window again. The right button opens a menu:
**Open settings editor** (starts `trofeo_config.exe`, which must be in the same folder, on the configuration file in use),
**Show / Hide window**, **Exit**. Exit shows the window again and quits the program.

- Nothing changes unless you turn it on. It needs a restart.
- If the program is started from Windows Terminal, the window that is hidden is the whole Terminal window (with all its tabs).
  The autostart task (`scripts/install-autostart.ps1 -Arguments "--start-in-tray"`) runs in its own console, which is the clean way.
- With `--hide-console` too there is no window to show: the icon still gives the editor and Exit.
- On other systems the option is ignored, with a warning.

## Two or more screens *(restart required)*

| Key | CLI | Values | Default |
|---|---|---|---|
| `lcd_index` | `--lcd-index` | `0`-`15` | `0` |
| `start_other_screens` | `--start-other-screens` | `true`/`false` | `true` |
| | `--lcd-list` | prints the screens and exits | |

With two (or more) Trofeo screens plugged in, **each screen has its own configuration file**, so each has its own
layout, colours, orientation and size, and **one copy of `trofeo_lcd.exe` drives each screen**. You do not start
the copies yourself:

- `trofeo.conf` is screen 1. The other screens are `trofeo-screen2.conf`, `trofeo-screen3.conf`, ... (up to 8)
  in the same folder.
- Each file says which connected screen it drives with `lcd_index`: `0` is the first screen plugged in, `1` the second.
  The USB screens (the 9.16 and 11.3 families) are counted first, then the HID ones (the 6.86 family).
- The first copy (the one you start, with `trofeo.conf`) starts a copy for every `trofeo-screenN.conf` next to it
  (`start_other_screens`, on by default; with no such file nothing changes). On Windows they all end together, whichever
  way the first one ends. What a copy prints goes to `trofeo-screenN.log` beside its file.
- `trofeo_lcd --lcd-list` lists the screens that are plugged in, with their numbers and where each is connected.

**In the settings editor** the *Screens* bar under the toolbar has a tab for each file (*Screen 1*, *Screen 2*, ...):
click one to edit that screen's settings, with its own preview. **+ Add a screen** creates the next file from the settings
of the screen you are on and sets its `lcd_index`; the things that exist once per computer (`deepcool`, `fps_monitor`,
`start_in_tray`, `screenshot_key`, `profile_key`) are switched off in the new file, so leave them to screen 1.
**Remove this screen** renames the file with `.removed` at the end (nothing is deleted). **Which is which?** runs
`--lcd-list` and shows the screens and their numbers; if the two screens come out the wrong way round, swap the two
`lcd_index` numbers (*System* section). The bar warns if two files use the same number. A new or removed screen,
and a changed `lcd_index`, apply after `trofeo_lcd` is restarted.

Things to know:

- **A screen that stops answering does not end the program.** After a USB error ("Pipe error") the program clears the
  USB pipe and carries on; if it keeps failing it connects to the screen again by itself, as many times as it takes (the
  screen shows its own logo meanwhile), and goes on with the same settings. This applies to a single screen too.
- At start-up the program tries for a minute to open its screen (the computer may have just started, or a copy may still
  be closing) before it gives up.
- The first copy looks at the other copies every few seconds: one that ended is started again after 5 seconds (waiting
  longer if it keeps ending, up to a minute). Both runs are in `trofeo-screenN.log`.
- If screen 1 cannot be opened (unplugged, or busy), the program stops there (after the minute) and does not start the others.
- Each copy reads its own file live, as before: only the keys marked as needing a restart do not.
- Both copies read the same sensors; the in-game FPS (`fps_monitor`) gets a trace session of its own for each copy, but it
  is enough to leave it on in one.
- Profiles and your own themes live in the folder next to the files, so both screens share them.
- Not verified on two real screens yet (only on one): please tell me how it goes.

## Other flags (not settings, but useful)

| Flag | What it does |
|---|---|
| `-h`, `--help` | Prints the full command-line option list and exits. |
| `--layout list` | Prints every layout name with its description and exits. |
| `--diag` | Prints GPU sensor diagnostics (which source is used for NVIDIA/AMD temperature, power, clock) and weather diagnostics (resolved location + a sample reading), then exits. Useful to check `weather_city` actually resolves to the place you meant, or why a GPU reading shows N/A. |

## Config file location

| CLI | Purpose |
|---|---|
| `--config <FILE>` | use this file instead of searching the default locations |

Without `--config`, the program looks for `trofeo.conf` (then `trofeo.config`)
next to the executable, then in the current working folder.

## Audio / adaptive FPS

`--idle-fps`/`--active-fps` rarely need changing, and — like the DeepCool
interval, OpenRGB and screenshot-hotkey options above — only exist as
command-line flags, not as `trofeo.conf` keys. `silence_threshold` and
`silence_timeout_ms`, on the other hand, **are** `trofeo.conf` keys (they
also still work as CLI flags, which take priority if both are set) and
apply live, no restart needed:

| Key | CLI | Values | Default |
|---|---|---|---|
| — | `--idle-fps <N>` | frames/sec | `2` |
| — | `--active-fps <N>` | frames/sec | `15` |
| `silence_threshold` | `--silence-threshold <N>` | `0.0`-`1.0` peak amplitude | `0.005` |
| `silence_timeout_ms` | `--silence-timeout-ms <N>` | milliseconds | `800` |
| `performance_max_fps` | — | `0` (no cap) or `1`-`30` frames/sec | `0` |
| `performance_sensor_interval_ms` | — | `250`-`5000` milliseconds | `500` |
| `performance_spectrum_fps` | — | `0` (every frame) or `5`-`60` analyses/sec | `0` |

The `performance_*` keys are read at start-up (restart after changing them), and their defaults
change nothing: `performance_max_fps` caps every screen, `performance_sensor_interval_ms` sets
how often CPU / memory / GPU / network / disk are read, `performance_spectrum_fps` how often the
spectrum is recomputed (the audio capture itself stays continuous).

The panel sends frames at `idle_fps` while there's no sound (to save CPU —
JPEG encoding + USB transfer are the main cost) and jumps to `active_fps` as
soon as sound is detected again; `silence_threshold`/`silence_timeout_ms`
tune how "silence" is detected: the loudest sample in each window is
compared against `silence_threshold`, and anything below it counts as
silence. Loopback capture reflects the actual system/app volume, so a quiet
listening level can end up under the default threshold and look like
silence — the EQ bars staying down even though something is playing is the
usual symptom. Lower the value (e.g. `0.001`) if that happens:

```ini
silence_threshold = 0.001
```

```
trofeo_lcd.exe --idle-fps 1 --active-fps 20
```

## Everything at a glance

```ini
# --- Look & feel ---
orientation = landscape
language = en
text_color = #FFFFFF
clock_color = #00C8FF
brightness = 95
background = C:\Pictures\bg.jpg
background_dim = 45
# ...or, instead of a picture, a soft animated effect (see "Animated background effect"):
# background_effect = plasma
# effect_palette = neon
# effect_speed = 30
# effect_brightness = 40

# --- What to show ---
show = cpu, gpu, mem, nowplaying, clock, spectrum, weather, ticker
hide = disk, gpu_fan

# --- Per-item styling (applies to default2, below) ---
cpu_size = 5
cpu_position = top-left
gpu_size = 4
gpu_position = top-right
weather_size = 3
weather_position = bottom-right
weather_color = #60B0E0
nowplaying_position = bottom
nowplaying_width = 45

# --- Weather ---
weather_city = Milano
weather_unit = c

# --- New version notice (restart to apply) ---
# update_check = true
# update_notice_secs = 8
# update_check_hours = 0

# --- Ticker (restart to apply ticker_source/ticker_refresh_min) ---
ticker_source = https://www.ansa.it/sito/ansait_rss.xml
ticker_refresh_min = 10
ticker_position = bottom
ticker_color = #FFC800

# --- Rotation: the per-item screen for 30s, then the weather panel for 5s ---
# (must say "default2" explicitly here for the per-item styling above to
# apply — plain "default" would show the classic screen instead)
layout = default2:30, weather:5
layout_interval = 15

# --- Panels ---
panel_opacity = 60
text_backdrop = true

# --- Pixel game under the clock ---
pixel_game = true
pixel_game_hero = both

# --- Music screen ---
music_screen = true
music_bg = gradient
music_bg_brightness = 40
music_stats = cpu, gpu, ram

# --- Spectrum ---
spectrum_style = led, area, mirror
spectrum_palette = fire, ocean, neon
layout_hold_on_music = true

# --- Units ---
net_unit = auto
mem_unit = gb

# --- Integrations (restart to apply) ---
deepcool = true
fps_monitor = true
# ticker_source/ticker_refresh_min and the update_* keys above also require a restart.
# screenshot hotkey, OpenRGB sync, idle/active FPS, hide_console: command-line
# only, not trofeo.conf keys — see the sections above.
```

```
:: launch shortcut / script, combining the command-line-only options above
trofeo_lcd.exe --screenshot-key f9 --openrgb-device Aorus --hide-console
```

See also [`trofeo.conf.example`](./trofeo.conf.example) for the same options
as inline comments you can uncomment directly, and the main
[`README.md`](./README.md) for setup, and the [`docs/`](./docs/README.md) folder for
the second-monitor mode, the sensors, autostart and build instructions.
