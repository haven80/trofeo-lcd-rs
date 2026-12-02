# trofeo-lcd-rs v3.7.0

Two or more screens, each with its own settings, managed from the settings editor.

## Added in 3.7.0

- **One configuration file per screen.** `trofeo.conf` is screen 1; the others are `trofeo-screen2.conf`, `trofeo-screen3.conf`, ... (up to 8) in the same folder. Every screen has its own layout, colours, orientation and size.
- **`lcd_index`** (`--lcd-index`): which connected screen a file drives (`0` = the first one plugged in, `1` = the second, ...). The USB screens (9.16 and 11.3) are counted first, then the HID ones (6.86).
- **The first copy starts the others.** `start_other_screens` (on by default; nothing changes without `-screenN` files): `trofeo_lcd` starts a copy of itself for every `trofeo-screenN.conf` next to its file. On Windows they all end together, however the first one ends. What each copy prints goes to `trofeo-screenN.log`.
- **`trofeo_lcd --lcd-list`** lists the screens that are plugged in, with their numbers and where each one is connected.
- **A Screens bar in the settings editor.** A tab for each file to switch between the screens, each with its own preview. **+ Add a screen** makes the next file from the settings of the screen you are on and sets its `lcd_index` (what exists once per computer, `deepcool`, `fps_monitor`, `start_in_tray`, `screenshot_key` and `profile_key`, is switched off in the new file). **Remove this screen** renames the file with `.removed` (nothing is deleted). **Which is which?** shows the connected screens and their numbers. The bar warns if two files use the same screen.
- **A screen that stops answering no longer ends the program.** After a USB error ("Pipe error") the program clears the pipe and carries on; if it keeps failing it connects to the screen again by itself, as many times as it takes, and goes on with the same settings (a single screen too). At start-up it tries for a minute to open the screen.
- **The first copy keeps the others going**: a copy that ended is started again after 5 seconds (longer if it keeps ending). Both runs are in `trofeo-screenN.log`.
- The in-game FPS monitor of each copy has a trace session of its own, so a second copy no longer stops the first one's.

## Notes

- Restart `trofeo_lcd` after adding or removing a screen or changing `lcd_index`.
- If screen 1 cannot be opened, the program stops there and does not start the others.
- This was not tried on two real screens yet (only on one): please report how it goes, above all the numbering of `--lcd-list` with two identical screens.
- Nothing changes with a single screen.
