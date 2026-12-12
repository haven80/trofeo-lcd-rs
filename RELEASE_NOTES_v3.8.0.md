# trofeo-lcd-rs v3.8.0

A calendar, a week of weather with modern icons, and rounded cards.

## Added in 3.8.0

- **Calendar screen** (`layout = calendar`): the month with today in an orange disc and the public holidays in red, the clock, the weather now and the next five days. It has a version for a portrait panel.
- **Week screen** (`layout = week`): the weather now and the next seven days, each with weekday, icon, high and low. Also in a portrait version.
- **Modern weather icons.** A sun with rays, soft clouds, drops, flakes and a bolt, drawn from shapes with smooth edges (clear, partly cloudy, cloudy, fog, drizzle, rain, snow, thunder). They replace the small bitmaps in the weather tile of the tiles layout, and are used by the new screens.
- **Three new elements for your own layouts** (`calendar`, `weather`, `forecast`): put the month, the icon of the weather now or the next days anywhere, in a row or a column, in the visual builder or by hand. `rect` gets `radius` for rounded cards. New texts for `{...}`: `{weather_deg}`, `{weather_text}`, `{weather_humidity}`, `{weather_high}`, `{weather_low}`, `{month}`, `{year}`.
- **Calendar tile** (`tiles = calendar, weather, clock | cpu, gpu, ram`).
- **Holidays of eight countries** (Italy, United States, United Kingdom, Germany, France, Spain, Portugal, Ukraine), worked out in the program, with no network. `calendar_country` (`auto` takes the country of the weather place, else of the language), `calendar_week_start` (`auto`, `monday`, `sunday`) and `calendar_extra` for your own days (`12-24, 08-15`). The calendar is in the language of the screen.

- **Weather bar** (`weather_bar = top | bottom`): a thin strip with the weather now, the next days, the date and the clock, on tiles, deck, orbit, cards, console, blueprint, dots, lanes, pillars, frame, steam and your own screens. Clock and date can be turned off, the background has an adjustable opacity (down to see-through) and the text is white or black (`weather_bar_*` options, also in the editor). Off by default.

## Light on CPU and memory

- The icons are drawn once for each condition and size and kept; a frame only copies a small picture. The calendar is text and a disc: nothing is loaded from the network or from a file.
- Free layouts are now drawn about three times faster: translucent rectangles, such as the background of nearly every layout, use whole numbers instead of decimals. The calendar and week screens take about 3 ms to draw on a 1920x462 screen, at the idle rate of 2 frames a second.

## Notes

- Nothing changes with the settings you already have.
- The holidays are the main national ones: for a regional day use `calendar_extra`.
- Notifications on the screen (Windows or the browser) are not in this version.
