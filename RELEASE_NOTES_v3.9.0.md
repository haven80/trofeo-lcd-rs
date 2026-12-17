# trofeo-lcd-rs v3.9.0

Four seasonal screens, with a Christmas one, and the temperature of Intel Core processors on Linux.

## Added in 3.9.0

- **Four seasonal screens**, each with a portrait version, drawn as ordinary free layouts:
  - `layout = winter`: a snowy night with a Christmas tree, fairy lights, gifts and a "Merry Christmas".
  - `layout = autumn`: a warm sunset with pumpkins and falling leaves.
  - `layout = spring`: a bright sky, green hills, clouds and daisies, on a light page.
  - `layout = summer`: a blue sky, a bright sun and the sea.

  Each shows the clock, the date, the weather with the next days, and CPU, GPU and memory with their bars. They are still pictures, drawn in about 4 ms (at the idle rate of 2 frames a second), so they cost next to nothing. Copy one in the layout editor to change the greeting, the colours or the readings.
- **Intel Core temperatures on Linux**: the CPU temperature of Intel processors is now read from `coretemp`.

## Notes

- Nothing changes with the settings you already have.
- The README has a thank-you to everyone who supports the project, a Christmas greeting, and a note that the seasonal themes were an idea of the author's daughter.
