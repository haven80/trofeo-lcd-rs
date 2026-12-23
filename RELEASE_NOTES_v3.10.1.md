# trofeo-lcd-rs v3.10.1

A Russian interface, and a performance log that names the thread behind a spike of the processor.

## Added in 3.10.1

- **Russian**, by Whishp (pull request #33): `language = ru` (or `rus`, `russian`) writes the labels, the weather conditions, the weekdays, the dates and the new-version banner in Russian. The settings editor has an `RU` button next to `IT` and `EN`, with every label and hint translated, and the search finds settings by their Russian names. `calendar_country = RU` adds the Russian holidays (`auto` picks them when the screen language is Russian).
- **`perf_log` names the busy thread.** Each line of `trofeo-perf.txt` now also lists the threads of the program that used at least 2% of a core in that minute, by name (`weather`, `pihole`, `now-playing-smtc`, `openrgb`, `ticker`, ...), and every background thread of the program now has a name. If the processor spikes for a few minutes, switch `perf_log` on (editor, *System*), and send the file after the spike together with what was running.

## Notes

- Nothing changes with the settings you already have: Russian is used only if you choose it, and `perf_log` is off by default.
